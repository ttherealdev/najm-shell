import QtQuick
import QtQuick.Effects
import M3Shapes
import Quickshell
import "../../components"
import "../../services"
import "../../theme"

Item {
    id: root
    required property var lock
    property bool preview: false
    readonly property var cfg: Config.lock

    readonly property string phase: lock.phase
    readonly property bool typing: lock.buffer.length > 0
    readonly property string initial: (lock.user || "?").charAt(0).toUpperCase()

    property date now: new Date()
    Timer {
        interval: 1000
        repeat: true
        running: root.visible
        onTriggered: root.now = new Date()
    }
    readonly property string hours: Qt.formatDateTime(now, cfg.clock24 ? "HH" : "h")
    readonly property string minutes: Qt.formatDateTime(now, "mm") + (cfg.seconds ? ":" + Qt.formatDateTime(now, "ss") : "")

    property real t: 0
    Component.onCompleted: {
        enter.start();
        input.forceActiveFocus();
        if (!Wallpaper.list.length)
            Wallpaper.refresh();
    }
    NumberAnimation {
        id: enter
        target: root
        property: "t"
        from: 0
        to: 1
        duration: Theme.anim.slow + 150
        easing.type: Easing.BezierSpline
        easing.bezierCurve: Theme.anim.emphasizedDecel
    }
    property real outShown: phase === "success" ? 1 : 0
    Behavior on outShown {
        NumberAnimation {
            duration: 480
            easing.type: Easing.InCubic
        }
    }

    readonly property string wall: {
        const p = Wallpaper.shown;
        if (!p)
            return "";
        if (!Wallpaper.isVideoPath(p))
            return "file://" + p;
        const e = Wallpaper.list.find(w => w.path === p);
        return e?.thumb ? "file://" + e.thumb : "";
    }
    Image {
        id: sky
        anchors.fill: parent
        fillMode: Image.PreserveAspectCrop
        asynchronous: true
        cache: false
        sourceSize.width: root.cfg.blur ? 1280 : root.width
        source: root.wall
        visible: !root.cfg.blur
    }
    MultiEffect {
        visible: root.cfg.blur
        anchors.fill: parent
        source: sky
        blurEnabled: true
        blur: 1
        blurMax: 64
        saturation: 0.1
        scale: 1.06 + 0.04 * root.outShown
        opacity: sky.status === Image.Ready ? 1 : 0
        Behavior on opacity {
            NumberAnimation {
                duration: Theme.anim.slow
            }
        }
    }
    Rectangle {
        anchors.fill: parent
        color: "black"
        opacity: root.cfg.dim
    }

    property real spin: 0
    NumberAnimation on spin {
        from: 0
        to: 360
        duration: 60000
        loops: Animation.Infinite
        running: root.visible && root.cfg.shapes
    }
    Repeater {
        model: root.cfg.shapes ? [
                                     {
                                         x: 0.1,
                                         y: 0.2,
                                         size: 520,
                                         shape: MaterialShape.SoftBurst,
                                         speed: 1
                                     },
                                     {
                                         x: 0.92,
                                         y: 0.78,
                                         size: 640,
                                         shape: MaterialShape.Cookie12Sided,
                                         speed: -0.7
                                     },
                                     {
                                         x: 0.86,
                                         y: 0.1,
                                         size: 260,
                                         shape: MaterialShape.Sunny,
                                         speed: 1.5
                                     },
                                     {
                                         x: 0.06,
                                         y: 0.9,
                                         size: 300,
                                         shape: MaterialShape.Clover8Leaf,
                                         speed: -1.2
                                     }
                                 ] : []
        MaterialShape {
            required property var modelData
            required property int index
            x: root.width * modelData.x - width / 2
            y: root.height * modelData.y - height / 2
            width: modelData.size
            height: width
            implicitSize: width
            shape: modelData.shape
            rotation: root.spin * modelData.speed
            color: index % 2 ? Colors.tertiary : Colors.primary
            opacity: 0.09 * root.t
        }
    }

    readonly property var dotShapes: [MaterialShape.Cookie4Sided, MaterialShape.Sunny, MaterialShape.Gem, MaterialShape.Clover4Leaf,
        MaterialShape.Pentagon, MaterialShape.SoftBurst, MaterialShape.Cookie6Sided, MaterialShape.Triangle, MaterialShape.Diamond]

    Item {
        id: front
        anchors.fill: parent
        opacity: root.t * (1 - root.outShown)
        scale: (0.96 + 0.04 * root.t) * (1 + 0.06 * root.outShown)

        Row {
            id: clock
            anchors {
                horizontalCenter: parent.horizontalCenter
                bottom: parent.verticalCenter
                bottomMargin: 120
            }
            spacing: 22
            Txt {
                text: root.hours
                font.pixelSize: 168
                font.weight: Font.Black
                font.features: {
                    "tnum": 1
                }
                color: Colors.primary
            }
            Column {
                anchors.verticalCenter: parent.verticalCenter
                spacing: 26
                Repeater {
                    model: 2
                    MaterialShape {
                        required property int index
                        width: 26
                        height: 26
                        implicitSize: 26
                        shape: index ? MaterialShape.Cookie4Sided : MaterialShape.Cookie6Sided
                        color: index ? Colors.tertiary : Colors.secondary
                        rotation: root.now.getSeconds() * 6 * (index ? -1 : 1)
                        Behavior on rotation {
                            RotationAnimation {
                                duration: 600
                                direction: RotationAnimation.Shortest
                                easing.type: Easing.OutBack
                            }
                        }
                    }
                }
            }
            Txt {
                text: root.minutes
                font.pixelSize: 168
                font.weight: Font.Black
                font.features: {
                    "tnum": 1
                }
                color: Colors.textOnSurface
            }
        }
        Txt {
            visible: root.cfg.showDate
            anchors {
                horizontalCenter: parent.horizontalCenter
                top: clock.bottom
                topMargin: -10
            }
            text: Qt.formatDateTime(root.now, "dddd, d MMMM")
            font.pixelSize: 26
            font.weight: Font.Medium
            color: Colors.textOnSurface
            opacity: 0.85
        }

        Column {
            anchors {
                horizontalCenter: parent.horizontalCenter
                top: parent.verticalCenter
                topMargin: 10
            }
            spacing: 14

            Item {
                anchors.horizontalCenter: parent.horizontalCenter
                width: 112
                height: 112
                MaterialShape {
                    id: face
                    anchors.centerIn: parent
                    width: 104
                    height: 104
                    implicitSize: 104
                    shape: root.phase === "checking" ? MaterialShape.Gem : root.phase === "error" ? MaterialShape.Square : root.phase === "success"
                                                                                                    ? MaterialShape.Circle : root.typing
                                                                                                      ? MaterialShape.SoftBurst :
                                                                                                        MaterialShape.Cookie12Sided
                    color: root.phase === "error" ? Colors.errorContainer : root.phase === "success" ? Colors.primary :
                                                                                                       Colors.primaryContainer

                    scale: root.phase === "success" ? 1.35 : root.typing ? 1.04 : 1
                    animationDuration: Theme.anim.island
                    animationEasing.type: Easing.OutBack
                    Behavior on color {
                        ColorAnimation {
                            duration: Theme.anim.medium
                        }
                    }
                    Behavior on scale {
                        Anim {
                            type: "island"
                        }
                    }
                    property real turn: 0
                    rotation: turn + root.lock.buffer.length * 9
                    Behavior on rotation {
                        enabled: root.phase !== "checking"
                        Anim {
                            type: "island"
                        }
                    }
                    NumberAnimation on turn {
                        running: root.phase === "checking"
                        from: 0
                        to: 360
                        duration: 900
                        loops: Animation.Infinite
                        onRunningChanged: if (!running)
                                              face.turn = 0
                    }
                }
                Txt {
                    anchors.centerIn: parent
                    text: root.phase === "error" ? "!" : root.initial
                    font.pixelSize: 44
                    font.weight: Font.Black
                    color: root.phase === "error" ? Colors.textOnErrorContainer : root.phase === "success" ? Colors.textOnPrimary :
                                                                                                             Colors.textOnPrimaryContainer

                }
            }
            Txt {
                anchors.horizontalCenter: parent.horizontalCenter
                text: root.lock.user
                font.pixelSize: Theme.font.large
                font.weight: Font.DemiBold
                color: Colors.textOnSurface
            }
            Txt {
                visible: root.cfg.greeting !== ""
                anchors.horizontalCenter: parent.horizontalCenter
                text: root.cfg.greeting
                color: Colors.textOnSurfaceVariant
            }

            Rectangle {
                id: pill
                anchors.horizontalCenter: parent.horizontalCenter
                width: 400
                height: 64
                radius: 32
                color: Qt.alpha(Colors.surfaceContainerHigh, 0.9)
                border.width: 2
                border.color: root.phase === "error" ? Colors.error : input.activeFocus ? Qt.alpha(Colors.primary, 0.7) : "transparent"
                Behavior on border.color {
                    ColorAnimation {
                        duration: Theme.anim.fast
                    }
                }

                property real shake: 0
                transform: Translate {
                    x: pill.shake
                }
                SequentialAnimation {
                    id: shaker
                    NumberAnimation {
                        target: pill
                        property: "shake"
                        to: -16
                        duration: 60
                    }
                    NumberAnimation {
                        target: pill
                        property: "shake"
                        to: 14
                        duration: 80
                    }
                    NumberAnimation {
                        target: pill
                        property: "shake"
                        to: -9
                        duration: 80
                    }
                    NumberAnimation {
                        target: pill
                        property: "shake"
                        to: 5
                        duration: 80
                    }
                    NumberAnimation {
                        target: pill
                        property: "shake"
                        to: 0
                        duration: 90
                    }
                }
                Connections {
                    target: root.lock
                    function onPhaseChanged() {
                        if (root.lock.phase === "error")
                            shaker.restart();
                    }
                }

                Txt {
                    anchors.centerIn: parent
                    visible: !root.typing
                    text: root.phase === "checking" ? "Checking…" : "Type your password"
                    color: Colors.textOnSurfaceVariant
                    font.pixelSize: Theme.font.large
                }
                ListView {
                    id: dots
                    anchors {
                        left: parent.left
                        right: go.left
                        leftMargin: 22
                        rightMargin: 8
                        verticalCenter: parent.verticalCenter
                    }
                    height: 30
                    orientation: ListView.Horizontal
                    spacing: 6
                    interactive: false
                    clip: true
                    model: root.lock.buffer.length
                    onCountChanged: positionViewAtEnd()
                    delegate: MaterialShape {
                        required property int index
                        width: 22
                        height: 22
                        implicitSize: 22
                        anchors.verticalCenter: parent?.verticalCenter
                        shape: root.dotShapes[(index * 7 + 3) % root.dotShapes.length]
                        color: [Colors.primary, Colors.tertiary, Colors.secondary][index % 3]
                        rotation: index * 37
                        scale: 0
                        Component.onCompleted: pop.start()
                        NumberAnimation on scale {
                            id: pop
                            running: false
                            to: 1
                            duration: Theme.anim.island
                            easing.type: Easing.OutBack
                            easing.overshoot: 2.4
                        }
                    }
                }
                MaterialShape {
                    id: go
                    anchors {
                        right: parent.right
                        rightMargin: 8
                        verticalCenter: parent.verticalCenter
                    }
                    width: 48
                    height: 48
                    implicitSize: 48
                    shape: goMouse.containsMouse ? MaterialShape.Cookie9Sided : MaterialShape.Circle
                    color: root.typing ? Colors.primary : Colors.surfaceContainerHighest
                    scale: goMouse.pressed ? 0.85 : 1
                    animationDuration: Theme.anim.island
                    Behavior on color {
                        ColorAnimation {
                            duration: Theme.anim.fast
                        }
                    }
                    Behavior on scale {
                        Anim {
                            type: "fast"
                        }
                    }
                    Icon {
                        anchors.centerIn: parent
                        name: root.phase === "checking" ? "hourglass_top" : "arrow_forward"
                        font.pixelSize: 24
                        color: root.typing ? Colors.textOnPrimary : Colors.textOnSurfaceVariant
                    }
                    MouseArea {
                        id: goMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: root.lock.submit()
                    }
                }
                TextInput {
                    id: input
                    width: 1
                    height: 1
                    opacity: 0
                    focus: true
                    echoMode: TextInput.Password
                    text: root.lock.buffer
                    onTextChanged: if (root.lock.buffer !== text)
                                       root.lock.buffer = text
                    readOnly: root.phase === "checking" || root.phase === "success"
                    onAccepted: root.lock.submit()
                    Keys.onEscapePressed: {
                        if (text)
                            root.lock.buffer = "";
                        else
                            root.lock.close();
                    }
                    onActiveFocusChanged: if (!activeFocus)
                                              refocus.restart()
                }
                Timer {
                    id: refocus
                    interval: 50
                    onTriggered: input.forceActiveFocus()
                }
                MouseArea {
                    anchors.fill: parent
                    z: -1
                    onClicked: input.forceActiveFocus()
                }
            }
            Txt {
                anchors.horizontalCenter: parent.horizontalCenter
                height: 22
                text: root.lock.message || (root.preview ? "Preview · Esc to close" : "")
                color: root.lock.message ? Colors.error : Colors.textOnSurfaceVariant
                font.pixelSize: Theme.font.small
                font.weight: Font.Medium
            }
        }

        Rectangle {
            visible: root.cfg.showMedia && Media.active && Media.title !== ""
            anchors {
                left: parent.left
                bottom: parent.bottom
                margins: 36
            }
            width: Math.min(440, mediaRow.implicitWidth + 24)
            height: 76
            radius: 38
            color: Qt.alpha(Colors.surfaceContainerHigh, 0.85)
            Row {
                id: mediaRow
                anchors {
                    left: parent.left
                    leftMargin: 10
                    verticalCenter: parent.verticalCenter
                }
                spacing: 12
                Rectangle {
                    width: 56
                    height: 56
                    radius: 28
                    anchors.verticalCenter: parent.verticalCenter
                    color: Colors.primaryContainer
                    clip: true
                    Image {
                        anchors.fill: parent
                        source: Media.artUrl
                        sourceSize: Qt.size(112, 112)
                        fillMode: Image.PreserveAspectCrop
                        asynchronous: true
                        cache: false
                        layer.enabled: true
                        layer.effect: MultiEffect {
                            maskEnabled: true
                            maskSource: artMask
                        }
                    }
                    Rectangle {
                        id: artMask
                        anchors.fill: parent
                        radius: 28
                        visible: false
                        layer.enabled: true
                    }
                }
                Column {
                    anchors.verticalCenter: parent.verticalCenter
                    Txt {
                        width: Math.min(implicitWidth, 250)
                        text: Media.title
                        elide: Text.ElideRight
                        font.weight: Font.DemiBold
                    }
                    Txt {
                        width: Math.min(implicitWidth, 250)
                        text: Media.artist
                        elide: Text.ElideRight
                        color: Colors.textOnSurfaceVariant
                        font.pixelSize: Theme.font.small
                    }
                }
                IconButton {
                    anchors.verticalCenter: parent.verticalCenter
                    icon: "skip_previous"
                    onClicked: Media.previous()
                }
                IconButton {
                    anchors.verticalCenter: parent.verticalCenter
                    icon: Media.playing ? "pause" : "play_arrow"
                    kind: "tonal"
                    onClicked: Media.togglePlaying()
                }
                IconButton {
                    anchors.verticalCenter: parent.verticalCenter
                    icon: "skip_next"
                    onClicked: Media.next()
                }
            }
        }

        Row {
            visible: root.cfg.showPower
            anchors {
                right: parent.right
                bottom: parent.bottom
                margins: 36
            }
            spacing: 10
            Repeater {
                model: [
                    {
                        id: "sleep",
                        icon: "bedtime",
                        label: "Sleep",
                        shape: MaterialShape.Cookie6Sided,
                        cmd: ["systemctl", "suspend"]
                    },
                    {
                        id: "reboot",
                        icon: "restart_alt",
                        label: "Restart",
                        shape: MaterialShape.Cookie9Sided,
                        cmd: ["systemctl", "reboot"],
                        confirm: true
                    },
                    {
                        id: "off",
                        icon: "power_settings_new",
                        label: "Shut down",
                        shape: MaterialShape.SoftBurst,
                        cmd: ["systemctl", "poweroff"],
                        confirm: true
                    }
                ]
                Item {
                    id: pw
                    required property var modelData
                    readonly property bool armed: root.armedId === modelData.id
                    width: 64
                    height: 76
                    MaterialShape {
                        id: pwShape
                        anchors {
                            horizontalCenter: parent.horizontalCenter
                            top: parent.top
                        }
                        width: 52
                        height: 52
                        implicitSize: 52
                        shape: pw.armed || pwMouse.containsMouse ? pw.modelData.shape : MaterialShape.Circle
                        color: pw.armed ? Colors.errorContainer : pwMouse.containsMouse ? Colors.secondaryContainer : Qt.alpha(Colors.surfaceContainerHigh,
                                                                                                                               0.85)
                        rotation: pwMouse.containsMouse ? 30 : 0
                        animationDuration: Theme.anim.island
                        Behavior on color {
                            ColorAnimation {
                                duration: Theme.anim.fast
                            }
                        }
                        Behavior on rotation {
                            Anim {
                                type: "island"
                            }
                        }
                        Icon {
                            anchors.centerIn: parent
                            rotation: -pwShape.rotation
                            name: pw.modelData.icon
                            font.pixelSize: 22
                            color: pw.armed ? Colors.textOnErrorContainer : pwMouse.containsMouse ? Colors.textOnSecondaryContainer :
                                                                                                    Colors.textOnSurface

                        }
                    }
                    Txt {
                        anchors {
                            horizontalCenter: parent.horizontalCenter
                            bottom: parent.bottom
                        }
                        text: pw.armed ? "Again" : pw.modelData.label
                        font.pixelSize: Theme.font.small
                        color: pw.armed ? Colors.error : Colors.textOnSurfaceVariant
                    }
                    MouseArea {
                        id: pwMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            if (pw.modelData.confirm && !pw.armed) {
                                root.armedId = pw.modelData.id;
                                disarm.restart();
                                return;
                            }
                            root.armedId = "";
                            if (!root.preview)
                                Quickshell.execDetached(pw.modelData.cmd);
                        }
                    }
                }
            }
        }

        Row {
            anchors {
                horizontalCenter: parent.horizontalCenter
                bottom: parent.bottom
                bottomMargin: 44
            }
            spacing: 18
            Row {
                visible: root.cfg.showBattery && Power.hasBattery
                spacing: 6
                Icon {
                    name: Power.icon
                    font.pixelSize: 18
                    color: Colors.textOnSurfaceVariant
                    anchors.verticalCenter: parent.verticalCenter
                }
                Txt {
                    text: Power.percent + "%"
                    color: Colors.textOnSurfaceVariant
                    anchors.verticalCenter: parent.verticalCenter
                }
            }
            Row {
                visible: Idle.caffeine
                spacing: 6
                Icon {
                    name: "coffee"
                    fill: 1
                    font.pixelSize: 18
                    color: Colors.tertiary
                    anchors.verticalCenter: parent.verticalCenter
                }
                Txt {
                    text: "Caffeine on"
                    color: Colors.textOnSurfaceVariant
                    anchors.verticalCenter: parent.verticalCenter
                }
            }
        }
    }

    property string armedId: ""
    Timer {
        id: disarm
        interval: 3000
        onTriggered: root.armedId = ""
    }
}
