# Tamagotchi components and project context

Document date is November 19, 2026.

This document supports handing the project over to another chat and continuing development. The list comes from the last checked Ozon cart. The user reported placing the order. The order history was not checked separately. Specifications come from listings, photos, and documentation reviewed at the time. The parts had not yet been physically checked.

## 1. What we are building

A custom desktop Tamagotchi prototype:

- ESP32-S3 microcontroller running a program written in **Rust**.
- A color display around 2″. The final kit includes a **2.4″ ST7789V**.
- Controls use encoder rotation, the encoder push switch, and separate buttons.
- Software generates simple sounds and melodies through a **passive buzzer**.
- Power comes from a computer or USB charger. The design uses no battery or charging module.
- The first assembly is **solderless**, using preinstalled pin headers, Dupont leads, and a solderless breadboard.
- There is no enclosure yet. The parts can be spread across the work surface, and continuous operation is outside the initial requirements.

Generate sound in Rust as requested. microSD audio playback and a full speaker with an amplifier are outside the first version.

## 2. Final parts list

These prices were recorded during selection and represent historical listings. The actual amount paid was not confirmed. The cart contained one unit or pack per line.

| No. | Component | Quantity per line | Price at selection | Ozon item number |
|---|---|---|---:|---|
| 1 | ESP32-S3-DevKitC-1 N16R8, USB-C, presoldered pins | 1 board | 790 ₽ | 5648908176 |
| 2 | ST7789V SPI TFT, 2.4″, 240 × 320 | 1 display | 517 ₽ | 2943937148 |
| 3 | KY-040 / HW-040 encoder with push switch and knob | 1 module | 171 ₽ | 3500519336 |
| 4 | KY-006 / HW-508 passive buzzer | 1 module | 238 ₽ | 1633038085 |
| 5 | ULN2003 driver board, Type 2 (`ТИП2`) | 1 module | 133 ₽ | 3475232775 |
| 6 | MB102 solderless breadboard, 830 points | 1 board | 254 ₽ | Unrecorded |
| 7 | Dupont leads, 20 cm, three types | 120 leads: 40 + 40 + 40 | 283 ₽ | Unrecorded |
| 8 | KAN0610-0731B tactile switches, 6 × 6 × 7 mm | 10 switches | 114 ₽ | Unrecorded |
| 9 | DT830B multimeter | 1 meter | 427 ₽ | Unrecorded |

**Total at selection was 2,927 ₽ with the displayed discount or 3,201 ₽ with another payment method.**

An Apple USB-C data cable is already available. No new cable was added to the cart.

Item numbers and links for four lines were not recorded. Recover the exact listings from the user's order instead of substituting links to similar items.

## 3. ESP32-S3 microcontroller

**Listing** [ESP32-S3-DevKitC-1 N16R8](https://www.ozon.ru/product/5648908176/).

**Listing title** “ESP32-S3-DevKitC-1 N16R8 development board, Wi-Fi + Bluetooth, USB-C, for Arduino / ESP-IDF / MicroPython, presoldered pins.”

**Seller at selection** Chiky Mony.

### Specifications and role

- The ESP32-S3 is the main controller. It drives the display, reads buttons and the encoder, and generates the sound signal.
- The **N16R8** designation corresponds to 16 MB of Flash and 8 MB of PSRAM.
- GPIO logic levels are **3.3 V**.
- The board exposes 3.3 V, 5 V, and GND pins.
- The photos show two USB-C connectors and soldered pin headers.
- The listing gives approximate dimensions of 55 × 30 × 8 mm. Check the dimensions of the actual board after receipt.

The seller's general description gave conflicting memory specifications. Selection was based on the N16R8 title and photos. Confirm the actual memory capacity during the first connection if possible.

### Connection and placement

Power the first assembly through the board's USB port. All modules must share GND. Never apply 5 V to signal GPIOs.

The board can sit beside the breadboard and connect with female-ended leads. A wide ESP32 board can cover useful holes along the sides when mounted directly on the breadboard. This alone does not require a second breadboard.

Check the functions of both USB ports against the received board's markings. Compatible boards may place connectors differently from the original DevKitC.

### Rust

The Espressif Rust ecosystem supports the ESP32-S3. Options include `esp-hal` and an ESP-IDF approach. The final stack had yet to be selected. The S3 requires consideration of its Xtensa architecture and the corresponding toolchain.

Project GPIO assignments are **still open**. Account for pins used by Flash and PSRAM, bootstrapping pins, and USB when choosing them. In particular, do not assume GPIO35–37 are free on the Octal PSRAM variant. Avoid GPIO0, 3, 45, and 46 unless their bootstrapping functions and limitations are understood.

## 4. ST7789V 2.4″ color display

**Listing** [ST7789V SPI TFT, 2.4″](https://www.ozon.ru/product/2943937148/).

**Listing title** “SPI color TFT display based on ST7789V (2.4 inches), 1 unit.”

**Seller at selection** Elektro-Kot (`Электро-Кот`).

### Specifications

- Diagonal: **2.4″**.
- Controller: **ST7789V**.
- Resolution: **240 × 320 pixels**, or 320 × 240 in landscape.
- Interface: SPI.
- Supply according to the listing: 3.3–5 V.
- Logic levels: 3.3 V TTL.
- Board dimensions according to the listing: **77 × 42 mm**.
- Active area according to the listing: about 36.7 × 49 mm.
- The photos show a red board with a pin header fitted and a microSD slot on the back.

The photos in this specific listing suggest the main header comes soldered. The seller's answers about other sizes do not confirm what ships with the 2.4″ version. Compare the received module with the photos.

### Connections

The display typically needs power, ground, SPI CLK/SCK, MOSI, CS, DC, and RESET. Board labels may include `SCK`, `SDI`, `SDA`, `DC`, `RS`, or `RST`. Follow the actual markings since another display may use a different pin order.

Follow the specific module's circuit when connecting the backlight. Do not assume the LED pin is a low-current logic input or power the backlight directly from a GPIO without checking the circuit. Separate PWM brightness control is unnecessary for the first startup.

The first version uses no microSD. Leave any extra memory-card or touch-controller pins disconnected. Touch input is outside project scope, and extra pins alone do not establish that a touch sensor is fitted.

### Rust and mechanical fit

An ST7789-family driver is suitable, such as the ST7789 model in `mipidsi` with `embedded-graphics`. At first startup, configure orientation, color order, and any offsets for the specific panel.

Position the display separately from the breadboard. Attach female Dupont ends to its pin header. A straight or right-angle header changes the direction of the wires while retaining the same electrical interface. Allow for protruding connectors and space to bend the wires when designing the enclosure.

## 5. KY-040 / HW-040 encoder

**Listing** [Encoder with push switch and knob](https://www.ozon.ru/product/3500519336/).

**Seller at selection** Polyus (`Полюс`).

- The mechanical rotary encoder detects rotation in both directions.
- Pressing the shaft works as a separate button.
- A knob is included.
- The photos show a soldered five-pin header.
- Typical pin labels are `CLK`, `DT`, `SW`, `+`, and `GND`.

The plan is to power the module at **3.3 V** so its pull-ups cannot apply 5 V to the ESP32 GPIOs. The listing specifies 5 V, and this is a mechanical module. Check the actual traces and pull-ups on the received board.

Connect `CLK` and `DT` to two digital inputs and `SW` to a third. Software needs to handle contact bounce and the encoder state sequence. The module can sit beside the breadboard with premade leads.

## 6. KY-006 / HW-508 passive buzzer

**Listing** [Passive buzzer](https://www.ozon.ru/product/1633038085/).

**Seller at selection** Goujon.

- This is a passive sound module. An external periodic signal sets the sound frequency.
- It suits beeps, event cues, and simple monophonic melodies.
- It is unsuitable for high-quality reproduction of speech or music.
- The listing states a 1.5–15 V supply and a 1.5–2.5 kHz frequency range. These seller figures do not guarantee uniform volume across the range.
- The listing gives a board size of about 18 × 14 mm.
- The photo shows a board with a soldered three-pin header.

The ESP32 will generate PWM for tones. Frequency changes produce notes, and switching the output on and off controls durations and pauses. Prefer hardware PWM to toggling GPIO through software delays.

The buzzer was selected with a separate ULN2003 driver. Do not connect its load directly to a GPIO. The exact current and transducer type of the received part are unconfirmed.

On similar KY-006 boards, the outer pins are labeled `S` and `−`, and the middle pin may be unconnected. **Verify polarity, the function of pin S, and whether the middle pin is unconnected on the received board** before using the circuit below. Do not assume S is a logic input to a built-in amplifier.

## 7. ULN2003 driver, Type 2 (`ТИП2`)

**Listing** [ULN2003, Type 2](https://www.ozon.ru/product/3475232775/).

**Seller at selection** TIXER.

### Purpose

The ULN2003 uses a low-current ESP32 control signal to switch the sound load current. Its role is switching. It provides neither a digital audio amplifier nor a DAC.

The selected board's photo shows:

- Soldered inputs `IN1`–`IN7`.
- Accessible outputs for channels 1–7.
- Power and ground pins.
- A white motor connector, LEDs, and a power jumper.

Use the accessible pins. The motor and the mating plug for the white connector are unnecessary. The chip includes input resistors and clamp diodes. The ULN2003A specifications allow 3.3 V control for the small buzzer load. Verify 3.3 V control compatibility separately for any other load on the board.

### Planned audio circuit

This functional diagram still requires pin verification on the received module.

```text
ESP32 GPIO with PWM ─── ULN2003 IN1
ESP32 GND ───────────── ULN2003 GND
+5 V from ESP32 board ─ passive buzzer positive terminal
ULN2003 OUT1 ────────── passive buzzer negative terminal
Clamp diode COM ─────── +5 V
```

The ULN2003 output switches the load to ground and supplies no positive voltage. The transistor's voltage drop leaves less than the full 5 V across the buzzer.

Verify the `COM` connection to the power pin and the jumper position on the received board. Check any `VCC` pin before treating it as a direct COM connection. The original circuit does not include a separate resistor or clamp diode because the chip provides them when wired correctly.

## 8. MB102 solderless breadboard

- 830 tie points.
- Used for buttons and power distribution.
- Accepts wires and component leads without soldering.
- The central hole groups and side rails have different internal connections.

Do not assume all holes in one long row are connected. Some breadboards have a break in the middle of the power rails. Bridge rail sections with leads from the available set if needed. Rails on opposite sides may also be isolated from one another.

The ESP32, display, encoder, and audio modules can sit beside the breadboard. The build was planned as a desktop prototype and there was no guarantee that every part would fit directly on the MB102.

## 9. Dupont leads

One pack of approximately **20 cm** leads contains **120 individual wires**:

- 40 male-to-male, with a pin at both ends.
- 40 female-to-female, with a socket at both ends.
- 40 male-to-female, with one pin and one socket.

The standard connector pitch is 2.54 mm. Female ends fit over module pins and male ends plug into the breadboard. Use female-to-female leads between two modules with pin headers.

The preliminary estimate for an assembly with several buttons is about **25–35 leads**, including power leads and jumpers. The pack leaves spares. The original configuration assumes no additional leads.

These leads require no crimping, stripping, or soldering. Use consistent chosen colors for power and ground and verify connections against their labels. Lead color alone does not determine its function.

## 10. KAN0610-0731B buttons

- Tactile switches measuring 6 × 6 × 7 mm.
- The pack contains 10 switches. The number needed for the interface is undecided.
- Four through-hole leads. They may need careful adjustment to fit the breadboard.

A standard four-lead button has two pairs that are permanently connected internally. Pressing the button connects the two pairs. Identify the pairs with a multimeter so GPIO and ground do not end up on leads that are already connected.

The planned circuit puts the button between GPIO and GND and enables the ESP32's internal pull-up on the input. The released button reads high and the pressed button reads low. This circuit has no separate external resistors. Software handles debounce.

## 11. DT830B multimeter

- A bench aid outside the Tamagotchi circuit.
- Used to check voltage, resistance, button connections, and breadboard rails.
- The selected model has **no audible continuity mode**. Check connections using the resistance reading.

The battery type and whether one is included were not recorded for this order. Check on receipt. Any battery is for the multimeter alone.

Turn circuit power off before checking resistance and continuity. Never connect the meter in current mode directly between 5 V and GND.

## 12. USB and power

The user has an Apple USB-C data cable. The first startup requires a data-capable cable between the computer and the ESP32 USB port. A Type-C connector alone does not establish that a cable carries data.

Original power plan:

| Circuit | Planned power |
|---|---|
| ESP32-S3 | USB |
| Encoder | 3.3 V |
| Display signals | 3.3 V logic only |
| Display power | According to the received module's markings and circuit, within the claimed 3.3–5 V range |
| Buzzer through ULN2003 | 5 V rail |
| Buttons | GPIOs with internal pull-ups, switched to GND |

All grounds are common. Keep the 3.3 V and 5 V rails separate. Finalize display and backlight power based on the received board. ST7789 modules can have different pinouts.

## 13. Excluded items and reasons

- **Battery, power bank, charging module.** The current design uses USB power. The user already owns a power bank.
- **Full speaker and MAX98357A / SSM3582.** A passive buzzer provides simpler sound.
- **DFPlayer Mini and microSD audio.** These do not fit the selected approach of generating audio in Rust.
- **Crimping or stripping tools.** Premade Dupont leads need neither. There is no longer a separate speaker with leads to prepare.
- **Screwdriver set.** The initial build does not require one.
- **Soldering iron.** The first version uses presoldered connectors.
- **Enclosure.** It has yet to be selected or designed.

The earlier 2″ screen was dropped because its header needed soldering. The final selection is the **2.4″ screen, item number 2943937148**.

## 14. Checks after receipt

1. Check the ESP32 N16R8 marking, the ST7789V display, and the other modules against the order.
2. Confirm that the required headers are soldered in place and have not shipped loose in the bag.
3. Photograph both sides of the display, buzzer, and ULN2003 to establish the final pin map.
4. Check the 3.3 V and 5 V supplies and the breadboard rail connections.
5. Identify the buzzer pins and verify how COM connects to power on the ULN2003.
6. Assign specific ESP32 GPIOs for SPI, the encoder, buttons, and PWM.
7. Check the display, control inputs, and sound individually before integrating them.

The original plan needs no extra leads or wire-preparation tools. The kit had not yet been physically checked. Confirm that the delivery matches the listings, verify the specific pin labels, and determine the backlight power requirements.

## 15. Reference documentation

- [Espressif ESP32-S3-DevKitC-1 user guide](https://docs.espressif.com/projects/esp-dev-kits/en/latest/esp32s3/esp32-s3-devkitc-1/user_guide_v1.0.html). This covers the reference board. The seller's compatible board may have different routing and USB connector placement.
- [esp-hal for ESP32-S3](https://docs.espressif.com/projects/rust/esp-hal/main/esp32s3/esp_hal/index.html).
- [mipidsi](https://docs.rs/mipidsi/latest/mipidsi/).
- [ST7789 model in mipidsi](https://docs.rs/mipidsi/latest/mipidsi/models/struct.ST7789.html).
- [Texas Instruments ULN2003A](https://www.ti.com/product/ULN2003A).
- [Apple 60 W USB-C cable](https://www.apple.com/shop/product/mw493am/a/60w-usb-c-charge-cable-1-m), an example of a cable with USB 2 data support.

These links were retained from the kit review. Software library versions were not yet pinned in the project at the time.

## 16. Brief context for a new chat

> I'm building a solderless desktop Tamagotchi and want to program it in Rust. The ordered kit includes an ESP32-S3-DevKitC-1 N16R8 with presoldered pins, a 2.4″ 240 × 320 ST7789V SPI display with the header fitted, a KY-040/HW-040 encoder with push switch and knob, a KY-006/HW-508 passive buzzer, a prefabricated ULN2003 Type 2 (`ТИП2`) board, an 830-point MB102, 120 Dupont leads of 20 cm in three types, 10 buttons measuring 6 × 6 × 7 mm, and a DT830B multimeter. I already have a USB-C data cable. Power is USB only. Generate sounds in software without a DFPlayer or audio files. There is no enclosure yet, and modules can sit next to the breadboard. The GPIO table is still open. Before assembly, check the buzzer pins, ULN2003 COM, and the display's backlight supply against the received boards. The specifications and item numbers above identify the parts. Discuss any substitutions before making them.
