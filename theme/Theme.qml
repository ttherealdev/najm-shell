pragma Singleton
import QtQuick
import Quickshell

Singleton {
    component RadiusTokens: QtObject {
        readonly property int small: 8
        readonly property int medium: 16
        readonly property int large: 24
        readonly property int full: 999
    }
    readonly property RadiusTokens radius: RadiusTokens {}

    component SpacingTokens: QtObject {
        readonly property int xs: 4
        readonly property int sm: 8
        readonly property int md: 12
        readonly property int lg: 16
        readonly property int xl: 24
    }
    readonly property SpacingTokens spacing: SpacingTokens {}

    component FontTokens: QtObject {
        readonly property string family: "Inter"
        readonly property string icons: "Material Symbols Rounded"
        readonly property int small: 12
        readonly property int normal: 14
        readonly property int large: 16
    }
    readonly property FontTokens font: FontTokens {}

    component AnimTokens: QtObject {
        readonly property real k: Math.max(0.3, Config.motion.speed)
        readonly property int fast: 150 * k
        readonly property int medium: 300 * k
        readonly property int slow: 500 * k
        readonly property int island: 550 * k
        readonly property real overshoot: 1.2
        readonly property list<real> standard: [0.2, 0, 0, 1, 1, 1]
        readonly property list<real> emphasizedDecel: [0.05, 0.7, 0.1, 1, 1, 1]
        readonly property list<real> emphasizedAccel: [0.3, 0, 0.8, 0.15, 1, 1]
        readonly property list<real> expressiveSpatial: [0.38, 1.21, 0.22, 1, 1, 1]
        readonly property int spatial: 500 * k

        readonly property int drawer: 450 * k
        readonly property list<real> spring: [0.3, 1.25, 0.4, 1, 1, 1]
    }
    readonly property AnimTokens anim: AnimTokens {}

    component ButtonTokens: QtObject {
        readonly property int size: 40
        readonly property int iconSize: 20
    }
    readonly property ButtonTokens button: ButtonTokens {}

    component BarTokens: QtObject {
        readonly property string style: ["islands", "band", "pills"].indexOf(Config.bar.style) >= 0 ? Config.bar.style : "islands"

        readonly property int tuck: 26 + Math.max(14, Config.bar.flare)
        readonly property int step: (style === "pills" ? height / 2 : radius) + Math.max(14, Config.bar.flare)
        readonly property int lift: style === "pills" ? Math.max(0, Config.bar.gap) : 0
        readonly property int height: Config.bar.height
        readonly property int radius: Config.bar.radius
        readonly property int flare: Config.bar.flare
        readonly property real smoothing: 0.62
        readonly property int islandPadding: 8
        readonly property int edgePadding: 8
        readonly property int gap: 8
        readonly property int padding: 6
    }
    readonly property BarTokens bar: BarTokens {}

    component FrameTokens: QtObject {
        readonly property bool on: Config.frame.enabled && Config.frame.size > 0
        readonly property int size: on ? Config.frame.size : 0
        readonly property int radius: on ? Config.frame.radius : 0
        readonly property real opacity: Config.frame.opacity
    }
    readonly property FrameTokens frame: FrameTokens {}

    readonly property int reserveTop: frame.size + bar.lift * 2 + bar.height

    component WorkspaceTokens: QtObject {
        readonly property int slot: 28
        readonly property int trackPadding: 2
        readonly property real trailFactor: 1.5
    }
    readonly property WorkspaceTokens workspaces: WorkspaceTokens {}

    component TileTokens: QtObject {
        readonly property int size: 56
        readonly property int radius: 24
        readonly property int innerRadius: 4
        readonly property int gap: 2
        readonly property int iconSize: 22
    }
    readonly property TileTokens tile: TileTokens {}

    component PlayerTokens: QtObject {
        readonly property int width: 760
        readonly property int height: 500
        readonly property int radius: 30
        readonly property int padding: 22
        readonly property int art: 230
        readonly property int play: 64
        readonly property int wave: 3
        readonly property int wavelength: 26
        readonly property int stroke: 4
        readonly property int spinTurn: 28000
    }
    readonly property PlayerTokens player: PlayerTokens {}

    component LauncherTokens: QtObject {
        readonly property int width: 720
        readonly property int height: 540
        readonly property int wallHeight: 132
        readonly property int radius: 28
        readonly property int padding: 18
        readonly property int columns: 6
        readonly property int cellHeight: 112
        readonly property int tileShape: 62
        readonly property int tileIcon: 36
        readonly property int rowHeight: 58
        readonly property int fieldHeight: 60
        readonly property int stagger: 14
    }
    readonly property LauncherTokens launcher: LauncherTokens {}

    component SettingsTokens: QtObject {
        readonly property int width: 1100
        readonly property int height: 740
        readonly property int padding: 24
        readonly property int railWidth: 300
        readonly property int railRowHeight: 60
        readonly property int railShapeSize: 42
        readonly property int railLabelHeight: 32
        readonly property int railRowRadius: 5
        readonly property int rowGap: 3
        readonly property int headerShapeSize: 64
        readonly property int notch: 68
        readonly property int notchRadius: 20
        readonly property real fadeThroughScale: 0.92
    }
    readonly property SettingsTokens settings: SettingsTokens {}

    function hangX(ix, iw, w, alignLeft, lo, hi) {
        if (alignLeft) {
            const out = ix - bar.tuck;
            return out >= lo ? Math.min(out, hi - w) : Math.min(ix + bar.step, hi - w);
        }
        const out = ix + iw + bar.tuck - w;
        return out + w <= hi ? Math.max(out, lo) : Math.max(ix + iw - bar.step - w, lo);
    }
}
