#pragma once

#include <cstring>
#include <cmath>

// Starting limits for the demo. Adjust after checking the room conditions.
constexpr float TEMP_LIMIT_C = 30.0f;
constexpr float HUMIDITY_LIMIT = 70.0f;

struct Settings {
    bool monitoring = true;
    bool alarmEnabled = true;
    bool ledOn = false;
    bool displayOn = true;
};

// Each command sets an explicit value, so repeating a command is harmless.
inline bool applyCommand(Settings& settings, const char* cmd) {
    if (strcmp(cmd, "START") == 0) settings.monitoring = true;
    else if (strcmp(cmd, "STOP") == 0) settings.monitoring = false;
    else if (strcmp(cmd, "ALARM_ON") == 0) settings.alarmEnabled = true;
    else if (strcmp(cmd, "ALARM_OFF") == 0) settings.alarmEnabled = false;
    else if (strcmp(cmd, "LED_ON") == 0) settings.ledOn = true;
    else if (strcmp(cmd, "LED_OFF") == 0) settings.ledOn = false;
    else if (strcmp(cmd, "DISPLAY_ON") == 0) settings.displayOn = true;
    else if (strcmp(cmd, "DISPLAY_OFF") == 0) settings.displayOn = false;
    else return false;
    return true;
}

struct Report {
    Settings settings;
    float temp = NAN;
    float humidity = NAN;
    bool sampled = false;

    bool valid() const {
        return settings.monitoring && sampled && std::isfinite(temp) && std::isfinite(humidity);
    }

    bool abnormal() const {
        return valid() && (temp >= TEMP_LIMIT_C || humidity >= HUMIDITY_LIMIT);
    }

    bool sounding() const {
        return settings.alarmEnabled && abnormal();
    }

    const char* status() const {
        if (!settings.monitoring) return "Stopped";
        if (!sampled) return "Starting";
        if (!valid()) return "Sensor error";
        if (sounding()) return "ALARM";
        if (abnormal()) return "High (muted)";
        return "Normal";
    }
};
