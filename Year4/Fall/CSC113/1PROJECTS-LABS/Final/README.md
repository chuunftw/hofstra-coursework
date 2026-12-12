# CSC113 Final Project

An ESP32 monitors temperature and humidity and reports readings and alarm status to a Node-RED dashboard through HiveMQ. The dashboard controls the alarm, indicator LED, and OLED.

## What’s left

- [ ] Open this folder in VS Code with PlatformIO. Run a full build for **DOIT ESP32 DEVKIT V1**. The firmware passed a syntax check and logic tests, and the full board build is pending.
- [ ] Copy `src/wifi_secrets.example.h` to `src/wifi_secrets.h` and enter your Wi-Fi details locally. The credentials file is ignored by Git.
- [ ] Build the Node-RED dashboard. Subscribe to `csc113/ambientenv/publish` and display temperature, humidity, and alarm status. Use a simulated reading before connecting the board.
- [ ] Add Alarm, LED, and Display switches. Publish commands such as `{"ID":"Rc","cmd":"DISPLAY_OFF"}` to `csc113/ambientenv/listen`. The three controls use `ALARM_ON/OFF`, `LED_ON/OFF`, and `DISPLAY_ON/OFF` as pairs of commands.
- [ ] Wire and test the ESP32, DHT11, OLED, LED, and buzzer against the pin assignments in `src/main.cpp`. Upload the firmware and verify local readings, dashboard updates, all three switches, and the audible alarm. Verify battery operation.
- [ ] Design, print, and test-fit the enclosure within **100 × 100 × 50 mm** overall.
- [ ] Finish the data-flow diagram, electrical schematic, and Fritzing or Tinkercad wiring layout. Commit the exported Node-RED flow and update this README with final setup instructions and credits.
- [ ] Rehearse the live demo with real readings, dashboard controls, and an alarm event.

## Measurements for the enclosure

Record dimensions in millimeters. Measure the actual assembly with wires and connectors fitted.

- Overall length, width, and height of the ESP32 and its mounting base, plus USB port location and clearance for the cable.
- OLED board size, visible screen size and position, and mounting hole spacing if applicable.
- DHT11, buzzer, LED, and battery holder dimensions, with space for connectors and battery removal.
- A top and side photo of the layout with a ruler for reference.

Use those measurements to create a dimensioned enclosure drawing and a printable model with a screen opening, sensor vents, sound holes, and access to USB and the battery. Check the electrical schematic separately against the final wiring.
