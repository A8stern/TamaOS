use std::{
    convert::Infallible,
    io::{self, BufRead, Read, Write},
};

use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Deserialize;
use serde_json::{json, Value};
use tama_ui::{Game, PixelOutput, HEIGHT, WIDTH};

use super::scenario::{self, Batch, Step, MAX_MESSAGE};

const PROTOCOL: &str = "2025-11-25";

pub fn serve(mut input: impl BufRead, mut output: impl Write) -> io::Result<()> {
    let mut game = Game::default();
    let mut line = Vec::new();
    let mut initialized = false;
    loop {
        line.clear();
        if (&mut input)
            .take(MAX_MESSAGE + 1)
            .read_until(b'\n', &mut line)?
            == 0
        {
            return Ok(());
        }
        if line.len() as u64 > MAX_MESSAGE {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "MCP message exceeds 1 MiB",
            ));
        }
        let response = match serde_json::from_slice::<Value>(&line) {
            Ok(request) => dispatch(request, &mut game, &mut initialized),
            Err(_) => Some(rpc_error(Value::Null, -32700, "Invalid JSON")),
        };
        if let Some(response) = response {
            serde_json::to_writer(&mut output, &response)?;
            output.write_all(b"\n")?;
            output.flush()?;
        }
    }
}

fn rpc_error(id: Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}

fn dispatch(request: Value, game: &mut Game, initialized: &mut bool) -> Option<Value> {
    let id = request.get("id").cloned();
    let method = request["method"].as_str();
    if request["jsonrpc"] != "2.0"
        || method.is_none()
        || id
            .as_ref()
            .is_some_and(|id| !id.is_string() && id.as_i64().is_none() && id.as_u64().is_none())
    {
        return Some(rpc_error(Value::Null, -32600, "Invalid request"));
    }
    let id = id?;
    let params = &request["params"];
    let result = match method {
        Some("initialize") if !*initialized => {
            let Some(requested) = params["protocolVersion"].as_str() else {
                return Some(rpc_error(id, -32602, "Missing protocolVersion"));
            };
            let version = match requested {
                "2024-11-05" | "2025-03-26" | "2025-06-18" | PROTOCOL => requested,
                _ => PROTOCOL,
            };
            *initialized = true;
            json!({
                "protocolVersion": version,
                "capabilities": {"tools": {}},
                "serverInfo": {"name": "tama-test", "version": env!("CARGO_PKG_VERSION")}
            })
        }
        Some("ping") => json!({}),
        Some("tools/list") if *initialized => tools(),
        Some("tools/call") if *initialized => {
            let Some(name) = params["name"].as_str() else {
                return Some(rpc_error(id, -32602, "Missing tool name"));
            };
            let arguments = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            match call(name, arguments, game) {
                Ok(result) => result,
                Err(error) => content(json!({"error":error}), true),
            }
        }
        _ => return Some(rpc_error(id, -32601, "Method unavailable")),
    };
    Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
}

fn tools() -> Value {
    let steps = json!({"type":"array","maxItems":1024,"items":{"type":"object","oneOf":[
        {"properties":{"op":{"const":"press"},"key":{"enum":["left","right","confirm","back","care","rooms","visit"]}},
         "required":["op","key"],"additionalProperties":false},
        {"properties":{"op":{"const":"tick"},"ms":{"type":"integer","minimum":0,"maximum":u32::MAX}},
         "required":["op","ms"],"additionalProperties":false},
        {"properties":{"op":{"const":"expect"},"state":{"type":"object","minProperties":1}},
         "required":["op","state"],"additionalProperties":false}
    ]}});
    let resident = json!({"type":"integer","minimum":0,"description":"Zero-based resident index; defaults to 0"});
    json!({"tools":[
        {"name":"run_batch","description":"Run isolated gameplay scenarios. Returns pass count and failing steps. State keys: screen, resident, room, satiety, mood, cleanliness.",
         "inputSchema":{"type":"object","required":["scenarios"],"additionalProperties":false,
             "properties":{"scenarios":{"type":"array","minItems":1,"maxItems":64,
                 "items":{"type":"object","required":["name","steps"],"additionalProperties":false,
                     "properties":{"name":{"type":"string","minLength":1,"maxLength":100},"resident":resident,"steps":steps}}}}}},
        {"name":"step","description":"Apply ordered steps to this session and inspect its state. Send an empty array to read state. A failed assertion stops the sequence.",
         "inputSchema":{"type":"object","properties":{"steps":steps},"required":["steps"],"additionalProperties":false}},
        {"name":"reset","description":"Start a fresh interactive session on the home screen.",
         "inputSchema":{"type":"object","properties":{"resident":resident},"additionalProperties":false}},
        {"name":"frame","description":"Render the current interactive session as a PNG.",
         "inputSchema":{"type":"object","properties":{},"additionalProperties":false}}
    ]})
}

fn content(value: Value, is_error: bool) -> Value {
    json!({"content":[{"type":"text","text":value.to_string()}],"isError":is_error})
}

fn parse<T: serde::de::DeserializeOwned>(arguments: Value) -> Result<T, String> {
    serde_json::from_value(arguments).map_err(|error| error.to_string())
}

fn call(name: &str, arguments: Value, game: &mut Game) -> Result<Value, String> {
    match name {
        "run_batch" => {
            let summary = parse::<Batch>(arguments)?.run()?;
            Ok(content(json!(summary), false))
        }
        "step" => {
            #[derive(Deserialize)]
            #[serde(deny_unknown_fields)]
            struct Steps {
                steps: Vec<Step>,
            }
            let Steps { steps } = parse(arguments)?;
            scenario::validate_steps(&steps)?;
            Ok(match scenario::execute(game, steps) {
                Ok(state) => content(state, false),
                Err(failure) => content(json!(failure), true),
            })
        }
        "reset" => {
            #[derive(Deserialize)]
            #[serde(deny_unknown_fields)]
            struct Reset {
                #[serde(default)]
                resident: usize,
            }
            let Reset { resident } = parse(arguments)?;
            *game = scenario::new_game(resident)?;
            Ok(content(scenario::state(game), false))
        }
        "frame" if arguments == json!({}) => {
            let data = frame(game).map_err(|error| error.to_string())?;
            Ok(
                json!({"content":[{"type":"image","data":STANDARD.encode(data),"mimeType":"image/png"}]}),
            )
        }
        "frame" => Err("frame takes no arguments".into()),
        _ => Err("unknown tool".into()),
    }
}

struct RgbFrame(Vec<u8>);

impl PixelOutput for RgbFrame {
    type Error = Infallible;

    fn fill(&mut self, x: u16, y: u16, w: u16, h: u16, color: u16) -> Result<(), Self::Error> {
        let rgb = [
            (((color >> 11) & 31) * 255 / 31) as u8,
            (((color >> 5) & 63) * 255 / 63) as u8,
            ((color & 31) * 255 / 31) as u8,
        ];
        let right = x.saturating_add(w).min(WIDTH);
        if right > x {
            for row in y..y.saturating_add(h).min(HEIGHT) {
                let offset = usize::from(row) * usize::from(WIDTH);
                for pixel in self.0
                    [3 * (offset + usize::from(x))..3 * (offset + usize::from(right))]
                    .as_chunks_mut::<3>()
                    .0
                {
                    pixel.copy_from_slice(&rgb);
                }
            }
        }
        Ok(())
    }
}

fn frame(game: &Game) -> Result<Vec<u8>, png::EncodingError> {
    let mut rgb = RgbFrame(vec![0; usize::from(WIDTH) * usize::from(HEIGHT) * 3]);
    tama_ui::draw(game, &mut rgb).unwrap_or_else(|never| match never {});
    let mut result = Vec::new();
    let mut encoder = png::Encoder::new(&mut result, WIDTH.into(), HEIGHT.into());
    encoder.set_color(png::ColorType::Rgb);
    encoder.write_header()?.write_image_data(&rgb.0)?;
    Ok(result)
}
