// CSC113 final project. Based on MQTTIOTSensorLab and EspBreadBoardExp.
#include <Arduino.h>
#include <WiFi.h>
#include <Wire.h>
#include <U8g2lib.h>
#include <PubSubClient.h>
#include <ArduinoJson.h>
#include <DHT.h>
#include "monitor.h"

#if __has_include("wifi_secrets.h")
#include "wifi_secrets.h"
#else
#include "wifi_secrets.example.h"
#endif

// Reserve GPIO 21 and 22 for the OLED. The original DHT lab used 22.
constexpr uint8_t DHT_PIN = 4;
constexpr uint8_t OLED_SDA = 21;
constexpr uint8_t OLED_SCL = 22;
constexpr uint8_t LED_PIN = 19;
constexpr uint8_t BUZZER_PIN = 18;  // Passive piezo
constexpr uint8_t BUZZER_CHANNEL = 0;
constexpr uint32_t BUZZER_FREQUENCY_HZ = 2000;
constexpr unsigned long BUZZER_DURATION_MS = 160;
constexpr uint8_t BUZZER_PWM_BITS = 10;
constexpr uint16_t BUZZER_DUTY = 512;  // 50% duty cycle for a full square wave
constexpr unsigned long SAMPLE_MS = 2000;
constexpr unsigned long RETRY_MS = 5000;

constexpr char DEVICE_ID[] = "Ryan's ESP";
constexpr char LOCATION[] = "classroom";
constexpr char MQTT_SERVER[] = "broker.hivemq.com";
constexpr uint16_t MQTT_PORT = 1883;
constexpr char PUBLISH_TOPIC[] = "csc113/ambientenv/publish";
constexpr char SUBSCRIBE_TOPIC[] = "csc113/ambientenv/listen";

DHT dht(DHT_PIN, DHT11);
U8G2_SSD1306_128X64_NONAME_F_HW_I2C oled(U8G2_R0, U8X8_PIN_NONE, OLED_SCL, OLED_SDA);
bool oledReady = false;
WiFiClient wifiClient;
PubSubClient client(wifiClient);

// Each queue holds a complete snapshot. Only the latest one is needed.
QueueHandle_t settingsQueue;
QueueHandle_t reportQueue;

// Only the network task accesses MQTT. Example: {"ID":"Ryan's ESP","cmd":"LED_ON"}
void callback(char* topic, byte* payload, unsigned int length) {
    if (strcmp(topic, SUBSCRIBE_TOPIC) != 0) return;

    JsonDocument doc;
    if (deserializeJson(doc, payload, length)) return;
    if (doc["ID"] != DEVICE_ID || !doc["cmd"].is<const char*>()) return;

    static Settings requested;
    if (applyCommand(requested, doc["cmd"].as<const char*>())) {
        xQueueOverwrite(settingsQueue, &requested);
    }
}

bool publishReport(const Report& report) {
    JsonDocument doc;
    doc["ID"] = DEVICE_ID;
    doc["location"] = LOCATION;
    if (report.valid()) {
        doc["temp"] = report.temp;
        doc["humidity"] = report.humidity;
    }
    doc["status"] = report.status();
    doc["monitoring"] = report.settings.monitoring;
    doc["alarmEnabled"] = report.settings.alarmEnabled;
    doc["alarmActive"] = report.sounding();
    doc["abnormal"] = report.abnormal();
    doc["ledOn"] = report.settings.ledOn;
    doc["displayOn"] = report.settings.displayOn;

    String message;
    serializeJson(doc, message);
    return client.publish(PUBLISH_TOPIC, message.c_str());
}

void networkTask(void*) {
    WiFi.mode(WIFI_STA);
    WiFi.setSleep(true);
    WiFi.begin(WIFI_SSID, WIFI_PASSWORD);
    String clientId = "ESP32-" + WiFi.macAddress();
    client.setServer(MQTT_SERVER, MQTT_PORT);
    client.setCallback(callback);
    client.setBufferSize(512);
    client.setSocketTimeout(2);

    Report latest;
    bool pending = false;
    while (true) {
        if (WiFi.status() != WL_CONNECTED) {
            client.disconnect();
            vTaskDelay(pdMS_TO_TICKS(RETRY_MS));
            if (WiFi.status() != WL_CONNECTED) {
                Serial.println("Waiting for Wi-Fi. Retrying...");
                WiFi.reconnect();
            }
            continue;
        }

        if (!client.connected()) {
            if (!client.connect(clientId.c_str()) || !client.subscribe(SUBSCRIBE_TOPIC)) {
                Serial.println("MQTT connection or subscription failed. Retrying...");
                client.disconnect();
                vTaskDelay(pdMS_TO_TICKS(RETRY_MS));
                continue;
            }
            Serial.println("Connected to HiveMQ.");
            pending = true;
        }

        if (client.loop()) {
            if (xQueueReceive(reportQueue, &latest, 0) == pdPASS) pending = true;
            if (pending && publishReport(latest)) pending = false;
        }
        vTaskDelay(pdMS_TO_TICKS(50));
    }
}

constexpr float toFahrenheit(float celsius) {
    return celsius * 1.8f + 32.0f;
}

void chirpBuzzer() {
    ledcWrite(BUZZER_CHANNEL, BUZZER_DUTY);
    delay(BUZZER_DURATION_MS);
    ledcWrite(BUZZER_CHANNEL, 0);
}

bool startDisplay() {
    Wire.begin(OLED_SDA, OLED_SCL);
    for (uint8_t address = 0x3C; address <= 0x3D; ++address) {
        Wire.beginTransmission(address);
        if (Wire.endTransmission() != 0) continue;
        oled.setI2CAddress(address << 1);
        oled.begin();
        oled.setFont(u8g2_font_6x12_tr);
        Serial.printf("OLED detected at 0x%02X\n", address);
        return true;
    }
    Serial.println("OLED missing on SDA 21 / SCL 22.");
    return false;
}

void updateOutputs(const Report& report) {
    digitalWrite(LED_PIN, report.settings.ledOn ? HIGH : LOW);

    static bool alarmWasActive = false;
    const bool alarmSounding = report.sounding();
    if (alarmSounding && !alarmWasActive) {
        chirpBuzzer();
    }
    alarmWasActive = alarmSounding;

    if (!oledReady) return;
    oled.setPowerSave(!report.settings.displayOn);
    if (!report.settings.displayOn) return;

    oled.clearBuffer();
    oled.setCursor(0, 12);
    oled.print(report.status());
    if (report.valid()) {
        oled.setCursor(0, 28);
        oled.printf("Temp: %.1f F", toFahrenheit(report.temp));
        oled.setCursor(0, 44);
        oled.printf("Humidity: %.1f%%", report.humidity);
    }
    oled.setCursor(0, 60);
    oled.print(report.settings.alarmEnabled ? "Alarm enabled" : "Alarm disabled");
    oled.sendBuffer();
}

void setup() {
    Serial.begin(115200);
    pinMode(LED_PIN, OUTPUT);
    digitalWrite(LED_PIN, LOW);
    ledcSetup(BUZZER_CHANNEL, BUZZER_FREQUENCY_HZ, BUZZER_PWM_BITS);
    ledcWrite(BUZZER_CHANNEL, 0);
    ledcAttachPin(BUZZER_PIN, BUZZER_CHANNEL);
    dht.begin();
    oledReady = startDisplay();

    settingsQueue = xQueueCreate(1, sizeof(Settings));
    reportQueue = xQueueCreate(1, sizeof(Report));
    if (!settingsQueue || !reportQueue) {
        Serial.println("Unable to create FreeRTOS queues.");
        while (true) delay(1000);
    }
    if (WIFI_SSID[0] == '\0') {
        Serial.println("Local mode. Set credentials in src/wifi_secrets.h for MQTT.");
    } else if (xTaskCreate(networkTask, "MQTT", 8192, nullptr, 1, nullptr) != pdPASS) {
        Serial.println("Network task failed to start. Using local mode.");
    }
}

// The Arduino loop is a FreeRTOS task. It owns the sensor and outputs,
// so Wi-Fi retries cannot interrupt local readings or the alarm.
void loop() {
    static Report report;
    static unsigned long lastSample = millis();
    static bool firstRun = true;

    Settings requested;
    bool changed = xQueueReceive(settingsQueue, &requested, pdMS_TO_TICKS(100)) == pdPASS;
    if (changed) {
        report.settings = requested;
        if (!requested.monitoring) report.sampled = false;
    }

    if (report.settings.monitoring && millis() - lastSample >= SAMPLE_MS) {
        lastSample = millis();
        report.humidity = dht.readHumidity();
        report.temp = dht.readTemperature();
        report.sampled = true;
        changed = true;
    }

    if (firstRun || changed) {
        firstRun = false;
        updateOutputs(report);
        Serial.printf("%s: %s", DEVICE_ID, report.status());
        if (report.valid()) {
            const float tempF = toFahrenheit(report.temp);
            Serial.printf(" | %.1f F, %.1f%% Relative Humidity", tempF, report.humidity);
        }
        Serial.println();
        xQueueOverwrite(reportQueue, &report);
    }
}
