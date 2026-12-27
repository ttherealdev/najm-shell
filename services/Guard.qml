pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import "../theme"

// Another shell may have run since najm last did. `najm guard` puts back what it changed; this says what happened.
Singleton {
    id: root
    readonly property string cli: Quickshell.shellDir + "/cli/target/release/najm"

    Timer {
        interval: 1500
        running: Config.ready
        onTriggered: guard.running = true
    }
    Process {
        id: guard
        command: [root.cli, "guard"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    root.tell(JSON.parse(text));
                } catch (e) {
                    console.warn("guard:", e);
                }
            }
        }
    }

    function names(list) {
        return list.length < 2 ? list.join("") : list.slice(0, -1).join(", ") + " and " + list[list.length - 1];
    }
    function say(title, body) {
        Quickshell.execDetached(["notify-send", "-a", "najm", "--", title, body]);
    }
    function tell(r) {
        const why = {
            damaged: "The settings file was damaged",
            wiped: "Something reset your settings",
            missing: "The settings file was gone"
        }[r.repair?.status];
        if (why && r.repair.restored > 0)
            say("Your settings are back", why + ". najm put " + r.repair.restored + " of them back.");
        if (r.apps.length > 0)
            say("Colours are back", "Another program had changed " + names(r.apps) + ".");
        if (r.hyprlandReplaced)
            hypr.running = true;
        if (r.rivals.length > 0)
            say(names(r.rivals) + (r.rivals.length > 1 ? " are" : " is") + " running too", "It does part of najm's job, so the two can get in each other's way.");
    }
    Process {
        id: hypr
        command: ["sh", "-c", '[ "$(notify-send -a najm -A "back=$2" -- "$3" "$4")" = back ] && "$1" hypr install', "sh", root.cli, "Use najm's",
            "Hyprland has another config", "Another shell put its own in place of najm's."]
    }
}
