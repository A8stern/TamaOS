---
name: tamaos-wiring-diagrams
description: Draw labeled breadboard wiring diagrams for TamaOS when the user asks how to connect parts or show the current assembly.
---

# TamaOS wiring diagrams

Use designElectronics MCP for the Breadboard view. Inspect parts and connector IDs with `list_parts` and `get_part_info`. Place components with `add_part` and `place_on_breadboard`, then wire the actual endpoints with `connect`. If the installed MCP is not exposed in the chat, use its local stdio interface when available. Use `visualize` as a fallback or for an inset when the rendered layout obscures a connection.

## Preferred layout

- Show the ESP32 and breadboard with recognizable landmarks: USB connector, center channel, and labeled hole groups. Draw an installed pushbutton in its actual holes and show it spanning the channel when that matches the assembly.
- Represent the TFT and rotary encoder as simple pin headers. Put each module's actual silkscreen label next to its own pin, where the wire meets it. Show the used pins in verified order and name any omitted connections or jumper pads that must stay open below the drawing. Label a proxy header as schematic if it does not reproduce the physical order or spacing.
- Draw every wire separately. Label both endpoints with the real connector label, GPIO, or breadboard coordinate. Use red for power, dark for common ground, and distinguishable signal colors. Route wires around labels and keep them readable on a small screen.
- Use solid lines for verified or authorized trial connections and state which they are. Use dashed lines and a legend for conditional or future connections.

## Check and deliver

Use the latest hardware photos, project documentation, and measurements. Route electrical decisions through `tamaos-hardware-engineer`. Verify the connector order, breadboard side and numbered group, and separate power and ground nets. Check the rendered output against the editable netlist, especially if labels were added after export. Keep trial results and unresolved electrical assumptions explicit.

Save the editable `.dez` and export the Breadboard view as SVG. Lead with the inline diagram, using a PNG preview if needed, and link the labeled SVG and editable `.dez`. Keep captions in the user's language and pin labels verbatim. Follow the drawing with brief connection instructions or the required pre-power check.
