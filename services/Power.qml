pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Services.UPower
import Quickshell.Io

Singleton {
    id: root
    readonly property var device: UPower.displayDevice
    readonly property bool hasBattery: device?.isLaptopBattery ?? false
    readonly property int percent: Math.round((device?.percentage ?? 0) * 100)
    readonly property bool charging: device?.state === UPowerDeviceState.Charging || device?.state === UPowerDeviceState.FullyCharged
    readonly property bool onBattery: UPower.onBattery
    readonly property bool low: hasBattery && percent <= 15 && !charging
    readonly property real timeLeft: charging ? (device?.timeToFull ?? 0) : (device?.timeToEmpty ?? 0)
    readonly property string icon: charging ? "battery_charging_full" : percent >= 95 ? "battery_full" : "battery_" + Math.max(0, Math.round(
                                                                                                                                   percent / 100
                                                                                                                                   * 6)) + "_bar"

    property bool profilesAvailable: false
    property bool profilesChecked: false
    Process {
        running: true
        command: ["sh", "-c",
            "busctl --system --no-pager status org.freedesktop.UPower.PowerProfiles >/dev/null 2>&1 || busctl --system --no-pager status net.hadess.PowerProfiles >/dev/null 2>&1"]
        onExited: code => {
            root.profilesAvailable = code === 0;
            root.profilesChecked = true;
        }
    }
    readonly property string profile: PowerProfiles.profile === PowerProfile.PowerSaver ? "power-saver" : PowerProfiles.profile
                                                                                          === PowerProfile.Performance ? "performance" :
                                                                                                                         "balanced"
    readonly property bool hasPerformance: PowerProfiles.hasPerformanceProfile
    function setProfile(p) {
        PowerProfiles.profile = p === "power-saver" ? PowerProfile.PowerSaver : p === "performance" ? PowerProfile.Performance :
                                                                                                      PowerProfile.Balanced;
    }
    function timeText() {
        const s = timeLeft;
        if (!s || s <= 0)
            return "";
        const h = Math.floor(s / 3600), m = Math.round((s % 3600) / 60);
        return (h > 0 ? h + " h " : "") + m + " min" + (charging ? " to full" : " left");
    }
}
