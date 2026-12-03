#![cfg(target_os = "macos")]

use std::{
    io::{BufRead, BufReader, Write},
    process::{Command, Stdio},
};

use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};

#[test]
fn cli_and_stdio_mcp_run_the_same_isolated_batch() {
    let exe = env!("CARGO_BIN_EXE_tama-test");
    let fixture = concat!(env!("CARGO_MANIFEST_DIR"), "/scenarios/smoke.json");
    let batch: Value = serde_json::from_str(include_str!("../scenarios/smoke.json")).unwrap();
    use std::{env, fs, time::SystemTime};
    let nonce = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = env::temp_dir().join(format!("tama-test-{}-{nonce}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let cli = Command::new(exe)
        .args(["run", fixture])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert!(cli.status.success());
    let expected: Value = serde_json::from_slice(&cli.stdout).unwrap();
    assert_eq!(expected, json!({"passed":2,"failures":[]}));

    let mut child = Command::new(exe)
        .arg("mcp")
        .current_dir(&dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let mut request = |id, method, params| {
        writeln!(
            input,
            "{}",
            json!({"jsonrpc":"2.0","id":id,"method":method,"params":params})
        )
        .unwrap();
        let mut line = String::new();
        output.read_line(&mut line).unwrap();
        let response: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(response["id"], id);
        assert!(response.get("error").is_none(), "{response}");
        if method == "initialize" {
            writeln!(
                input,
                "{}",
                json!({"jsonrpc":"2.0","method":"notifications/initialized"})
            )
            .unwrap();
        }
        response["result"].clone()
    };
    assert_eq!(
        request(
            1,
            "initialize",
            json!({
                "protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}
            })
        )["protocolVersion"],
        "2025-11-25"
    );
    assert_eq!(
        request(2, "tools/list", json!({}))["tools"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
    let mut call = |id, name, arguments| {
        request(
            id,
            "tools/call",
            json!({
                "name":name,"arguments":arguments
            }),
        )
    };
    let decode = |result: Value| -> Value {
        serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap()
    };
    let before = decode(call(
        3,
        "step",
        json!({"steps":[{"op":"press","key":"care"}]}),
    ));
    assert_eq!(before["screen"], "care");
    for id in [4, 5] {
        assert_eq!(decode(call(id, "run_batch", batch.clone())), expected);
    }

    let mut mixed = batch;
    mixed["scenarios"][0]["name"] = json!("я".repeat(100));
    mixed["scenarios"][0]["steps"][1]["state"]["screen"] = json!("home");
    let path = dir.join("mixed.json");
    std::fs::write(&path, mixed.to_string()).unwrap();
    let cli = Command::new(exe)
        .arg("run")
        .arg(&path)
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(cli.status.code(), Some(1));
    let summary = decode(call(6, "run_batch", mixed));
    assert_eq!(
        summary,
        serde_json::from_slice::<Value>(&cli.stdout).unwrap()
    );
    assert_eq!(summary["passed"], 1);
    assert_eq!(summary["failures"][0]["step"], 2);
    assert_eq!(decode(call(7, "step", json!({"steps":[]}))), before);
    let frame = call(8, "frame", json!({}));
    let png = &frame["content"][0];
    assert_eq!(png["mimeType"], "image/png");
    let bytes = STANDARD.decode(png["data"].as_str().unwrap()).unwrap();
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let reader = decoder.read_info().unwrap();
    assert_eq!(reader.info().width, u32::from(tama_ui::WIDTH));
    assert_eq!(reader.info().height, u32::from(tama_ui::HEIGHT));
    assert!(!dir.join(".tamaos").exists());
    drop(input);
    assert!(child.wait().unwrap().success());
    fs::remove_file(path).unwrap();
    fs::remove_dir(dir).unwrap();
}
