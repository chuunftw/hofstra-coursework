# CSC113 ambient monitor

## Run a local test

1. Open the `node-red` folder in your local copy of the repository. Node.js and Node-RED must be installed. Start-Monitor.cmd uses your installed Node-RED and a separate runtime folder. If the dashboard is already running, just open the link.
2. Double-click Start-Monitor.cmd. Leave the window open. Once you see “Started flows”, open [the dashboard](http://127.0.0.1:1880/ambient). Press Ctrl+C in that window to stop it. Use only one server on port 1880.
3. Expect Simulated, Normal, 74.5 °F and 45.0% RH. Try the three switches independently. The sample is fixed and local. No MQTT connection is needed.

Alternatively, import ambient-flow.json via Menu → Import in an existing local Node-RED editor, then deploy. Use one copy only. This uses built-in HTTP, Template, Function, Inject and MQTT nodes. The page is at /ambient, without a trailing slash. Keep the editor and HTTP endpoints local.

## Switch to the device

After configuring Wi-Fi and uploading the firmware, open [the editor](http://127.0.0.1:1880/). Click the small button left of Connect live. Watch for a fresh reading before using the controls. Test sample returns to simulation. A fresh start loads the sample.

- Broker broker.hivemq.com on TCP 1883. Public, unencrypted and unauthenticated. Anyone can send or view messages. Keep credentials out of the flow and Git.
- Reports on csc113/ambientenv/publish must match the exact ID Ryan's ESP. Temperature arrives in Celsius. Missing or invalid readings are cleared. Live reports expire after 10 seconds.
- Commands on csc113/ambientenv/listen use QoS 0 with retain off. For example, `{"ID":"Ryan's ESP","cmd":"LED_ON"}` turns on the LED. The switches use ALARM, LED and DISPLAY with _ON or _OFF. Live switches reflect reported settings. The LED operates independently, and the buzzer chirps once when each new alarm begins.
- Export editor changes back to ambient-flow.json before submitting. Only the first launch seeds runtime/flows.json. Exclude runtime/ from Git. Keep your Wi-Fi credentials on the ESP32 side.

Built for CSC113 with Node-RED core nodes, the ESP32 monitor firmware and the HiveMQ public broker. The dashboard uses plain HTML, CSS and JavaScript.
