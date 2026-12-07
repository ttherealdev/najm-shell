import QtQuick
import QtQuick.Layouts
import M3Shapes
import Quickshell.Widgets
import "../../components"
import "../../services"
import "../../theme"

Item {
    id: root
    signal openSettings(string page)
    signal done
    implicitWidth: 620
    implicitHeight: col.implicitHeight + 32

    readonly property var d: Weather.data
    readonly property var now: Weather.now
    readonly property bool ok: Weather.ready
    readonly property string sky: now?.sky ?? "cloudy"
    readonly property bool day: now?.day ?? true
    readonly property bool imperial: d?.units === "imperial"

    function deg(v) {
        return v === null || v === undefined ? "–" : Math.round(v) + "°";
    }
    function celsius(v) {
        return imperial ? (v - 32) * 5 / 9 : v;
    }
    function tempColor(v) {
        const c = celsius(v);
        const stops = [[-5, "#7aa2f7"], [5, "#5ec4e8"], [14, "#7ed6a7"], [22, "#c9d86a"], [28, "#ffb454"], [36, "#f2706b"]];
        if (c <= stops[0][0])
            return stops[0][1];
        for (let i = 1; i < stops.length; i++)
            if (c <= stops[i][0]) {
                const t = (c - stops[i - 1][0]) / (stops[i][0] - stops[i - 1][0]);
                return Qt.tint(stops[i - 1][1], Qt.alpha(stops[i][1], t));
            }
        return stops[stops.length - 1][1];
    }
    readonly property var gradients: ({
            clear: day ? ["#3d8fd6", "#8fcdf2"] : ["#0a1633", "#26315c"],
            partly: day ? ["#4f8cc4", "#a9c8de"] : ["#121d38", "#353f62"],
            cloudy: day ? ["#66778a", "#a3afbb"] : ["#252d3a", "#454f5e"],
            fog: day ? ["#86929e", "#c2cad1"] : ["#2f363f", "#545c66"],
            rain: day ? ["#43546a", "#7c8a9a"] : ["#1b2330", "#3a4555"],
            storm: ["#232836", "#474f63"],
            snow: day ? ["#97adc1", "#dbe5ee"] : ["#3a4658", "#66768c"]
        })
    readonly property var grad: gradients[sky] ?? gradients.cloudy
    readonly property real minWeek: ok ? Math.min(...d.days.map(x => x.min)) : 0
    readonly property real maxWeek: ok ? Math.max(...d.days.map(x => x.max)) : 1
    readonly property string updatedText: {
        if (!d?.updated)
            return "";
        const m = Math.max(0, Math.round((Date.now() / 1000 - d.updated) / 60));
        return m < 1 ? "updated just now" : "updated " + m + " min ago";
    }
    function minutes(hhmm) {
        const p = (hhmm ?? "").split(":");
        return p.length === 2 ? +p[0] * 60 + +p[1] : 0;
    }
    readonly property real sunProgress: {
        if (!ok)
            return 0;
        const r = minutes(d.days[0].sunrise), s = minutes(d.days[0].sunset), n = minutes(d.localTime);
        return Math.max(0, Math.min(1, (n - r) / Math.max(1, s - r)));
    }
    function uvLabel(u) {
        return u < 3 ? "Low" : u < 6 ? "Moderate" : u < 8 ? "High" : u < 11 ? "Very high" : "Extreme";
    }
    function compass(deg) {
        return ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][Math.round(((deg ?? 0) % 360) / 45) % 8];
    }

    Component.onCompleted: if (Weather.enabled && !Weather.ready && !Weather.loading)
                               Weather.refresh(false)

    ColumnLayout {
        id: col
        anchors {
            left: parent.left
            right: parent.right
            top: parent.top
            margins: 16
        }
        spacing: 14

        ColumnLayout {
            visible: !root.ok
            Layout.fillWidth: true
            Layout.topMargin: 10
            Layout.bottomMargin: 10
            spacing: 10
            MaterialShape {
                Layout.alignment: Qt.AlignHCenter
                implicitSize: 76
                width: 76
                height: 76
                shape: MaterialShape.Puffy
                color: Colors.secondaryContainer
                Icon {
                    anchors.centerIn: parent
                    name: Weather.loading ? "cloud_sync" : Weather.enabled ? "cloud_off" : "partly_cloudy_day"
                    fill: 1
                    font.pixelSize: 34
                    color: Colors.textOnSecondaryContainer
                }
            }
            Txt {
                Layout.alignment: Qt.AlignHCenter
                text: Weather.loading ? "Reading the sky…" : !Config.weather.enabled ? "The weather is off" : (Weather.error || "No weather yet")
                font.pixelSize: Theme.font.large
                font.weight: Font.Bold
            }
            Txt {
                Layout.alignment: Qt.AlignHCenter
                Layout.maximumWidth: 420
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.WordWrap
                visible: !Weather.loading
                text: !Config.weather.enabled ? "Turn it on in Settings → Region & time. Your city is found from your time zone (or type one), and the forecast comes from Open-Meteo, free and without an account." : "Check the city name and your connection, then try again."
                color: Colors.textOnSurfaceVariant
            }
            RowLayout {
                Layout.alignment: Qt.AlignHCenter
                spacing: 8
                Pill {
                    visible: Weather.enabled && !Weather.loading
                    icon: "refresh"
                    label: "Try again"
                    onClicked: Weather.refresh(true)
                }
                Pill {
                    icon: "settings"
                    label: "Weather settings"
                    onClicked: root.openSettings("region")
                }
            }
        }

        ClippingRectangle {
            id: hero
            visible: root.ok
            Layout.fillWidth: true
            implicitHeight: 190
            radius: 26
            color: "transparent"
            Rectangle {
                anchors.fill: parent
            gradient: Gradient {
                GradientStop {
                    position: 0
                    color: root.grad[0]
                    Behavior on color {
                        ColorAnimation {
                            duration: 600
                        }
                    }
                }
                GradientStop {
                    position: 1
                    color: root.grad[1]
                    Behavior on color {
                        ColorAnimation {
                            duration: 600
                        }
                    }
                }
            }
            }

            Repeater {
                model: !root.day && (root.sky === "clear" || root.sky === "partly") ? 18 : 0
                delegate: Rectangle {
                    id: starDot
                    required property int index
                    x: (index * 137) % hero.width
                    y: (index * 53) % (hero.height * 0.75)
                    width: index % 3 === 0 ? 3 : 2
                    height: width
                    radius: width / 2
                    color: "white"
                    opacity: 0.4
                    SequentialAnimation on opacity {
                        loops: Animation.Infinite
                        PauseAnimation {
                            duration: (starDot.index * 233) % 1600
                        }
                        NumberAnimation {
                            to: 1
                            duration: 900
                        }
                        NumberAnimation {
                            to: 0.25
                            duration: 1100
                        }
                    }
                }
            }

            Item {
                visible: root.sky === "clear" || root.sky === "partly"
                x: hero.width - 150
                y: 18
                width: 110
                height: 110
                Rectangle {
                    anchors.centerIn: parent
                    width: 150
                    height: 150
                    radius: 75
                    visible: root.day
                    color: Qt.alpha("#ffe082", 0.18)
                }
                MaterialShape {
                    anchors.centerIn: parent
                    visible: root.day
                    width: 88
                    height: 88
                    implicitSize: 88
                    shape: MaterialShape.Sunny
                    color: "#ffd54f"
                    RotationAnimation on rotation {
                        loops: Animation.Infinite
                        from: 0
                        to: 360
                        duration: 40000
                    }
                }
                Rectangle {
                    anchors.centerIn: parent
                    visible: !root.day
                    width: 64
                    height: 64
                    radius: 32
                    color: "#f4f1d0"
                    Rectangle {
                        x: 18
                        y: -10
                        width: 64
                        height: 64
                        radius: 32
                        color: root.grad[0]
                    }
                }
            }

            Repeater {
                model: root.sky === "clear" ? 0 : root.sky === "partly" ? 2 : 4
                delegate: MaterialShape {
                    id: cloud
                    required property int index
                    readonly property real base: [0.5, 0.66, 0.42, 0.78][index] * hero.width
                    width: [150, 110, 130, 90][index]
                    height: width * 0.62
                    implicitSize: width
                    y: [24, 54, 76, 14][index]
                    shape: MaterialShape.Puffy
                    color: root.sky === "storm" || root.sky === "rain" ? "#c7ced8" : "white"
                    opacity: [0.85, 0.6, 0.7, 0.5][index]
                    x: base
                    SequentialAnimation on x {
                        loops: Animation.Infinite
                        NumberAnimation {
                            from: cloud.base
                            to: cloud.base + 40 + cloud.index * 12
                            duration: 9000 + cloud.index * 2500
                            easing.type: Easing.InOutSine
                        }
                        NumberAnimation {
                            to: cloud.base
                            duration: 9000 + cloud.index * 2500
                            easing.type: Easing.InOutSine
                        }
                    }
                }
            }

            Repeater {
                model: root.sky === "rain" || root.sky === "storm" ? 28 : 0
                delegate: Rectangle {
                    id: drop
                    required property int index
                    readonly property real lane: (index * 97) % hero.width
                    x: lane
                    width: 2
                    height: 14
                    radius: 1
                    rotation: 14
                    color: Qt.alpha("white", 0.55)
                    NumberAnimation on y {
                        loops: Animation.Infinite
                        from: -20 - (drop.index * 37) % 120
                        to: hero.height + 10
                        duration: 700 + (drop.index * 53) % 400
                    }
                }
            }

            Repeater {
                model: root.sky === "snow" ? 24 : 0
                delegate: Rectangle {
                    id: flake
                    required property int index
                    readonly property real lane: (index * 89) % hero.width
                    width: 4 + index % 3
                    height: width
                    radius: width / 2
                    color: "white"
                    opacity: 0.85
                    x: lane
                    NumberAnimation on y {
                        loops: Animation.Infinite
                        from: -10 - (flake.index * 41) % 140
                        to: hero.height + 10
                        duration: 3800 + (flake.index * 131) % 1800
                    }
                    SequentialAnimation on x {
                        loops: Animation.Infinite
                        NumberAnimation {
                            from: flake.lane
                            to: flake.lane + 14
                            duration: 1400
                            easing.type: Easing.InOutSine
                        }
                        NumberAnimation {
                            to: flake.lane
                            duration: 1400
                            easing.type: Easing.InOutSine
                        }
                    }
                }
            }

            Repeater {
                model: root.sky === "fog" ? 4 : 0
                delegate: Rectangle {
                    id: band
                    required property int index
                    width: hero.width * 0.9
                    height: 16
                    radius: 8
                    y: 40 + index * 34
                    color: Qt.alpha("white", 0.22)
                    SequentialAnimation on x {
                        loops: Animation.Infinite
                        NumberAnimation {
                            from: -60 + band.index * 20
                            to: 60 - band.index * 10
                            duration: 7000 + band.index * 1300
                            easing.type: Easing.InOutSine
                        }
                        NumberAnimation {
                            to: -60 + band.index * 20
                            duration: 7000 + band.index * 1300
                            easing.type: Easing.InOutSine
                        }
                    }
                }
            }

            Rectangle {
                anchors.fill: parent
                visible: root.sky === "storm"
                color: "white"
                opacity: 0
                SequentialAnimation on opacity {
                    loops: Animation.Infinite
                    PauseAnimation {
                        duration: 3200
                    }
                    NumberAnimation {
                        to: 0.55
                        duration: 60
                    }
                    NumberAnimation {
                        to: 0
                        duration: 180
                    }
                    NumberAnimation {
                        to: 0.35
                        duration: 50
                    }
                    NumberAnimation {
                        to: 0
                        duration: 300
                    }
                }
            }

            Rectangle {
                anchors.fill: parent
                gradient: Gradient {
                    orientation: Gradient.Horizontal
                    GradientStop {
                        position: 0
                        color: Qt.alpha("black", 0.28)
                    }
                    GradientStop {
                        position: 0.6
                        color: "transparent"
                    }
                }
            }

            Column {
                anchors {
                    left: parent.left
                    leftMargin: 22
                    verticalCenter: parent.verticalCenter
                }
                spacing: 2
                Row {
                    spacing: 5
                    Icon {
                        anchors.verticalCenter: parent.verticalCenter
                        name: "location_on"
                        fill: 1
                        font.pixelSize: 15
                        color: "white"
                    }
                    Txt {
                        anchors.verticalCenter: parent.verticalCenter
                        text: root.d?.place ?? ""
                        font.weight: Font.DemiBold
                        color: "white"
                    }
                }
                Txt {
                    text: root.deg(root.now?.temp)
                    font.pixelSize: 68
                    font.weight: Font.Bold
                    color: "white"
                }
                Txt {
                    text: root.now?.text ?? ""
                    font.pixelSize: Theme.font.large
                    font.weight: Font.DemiBold
                    color: "white"
                }
                Txt {
                    text: "Feels " + root.deg(root.now?.feels) + "   ·   H " + root.deg(root.d?.days?.[0]?.max) + "   L " + root.deg(root.d?.days?.[0]?.min)
                    font.pixelSize: Theme.font.small
                    color: Qt.alpha("white", 0.85)
                }
            }
        }

        ColumnLayout {
            visible: root.ok
            Layout.fillWidth: true
            spacing: 6
            Txt {
                text: "NEXT 24 HOURS"
                font.pixelSize: 11
                font.weight: Font.Bold
                font.letterSpacing: 1.2
                color: Colors.textOnSurfaceVariant
                Layout.leftMargin: 4
            }
            Flickable {
                id: hours
                Layout.fillWidth: true
                implicitHeight: 118
                contentWidth: Math.max(width, (root.d?.hours?.length ?? 0) * 54)
                contentHeight: height
                flickableDirection: Flickable.HorizontalFlick
                boundsBehavior: Flickable.StopAtBounds
                clip: true
                readonly property var list: root.d?.hours ?? []
                readonly property real lo: list.length ? Math.min(...list.map(h => h.temp)) : 0
                readonly property real hi: list.length ? Math.max(...list.map(h => h.temp)) : 1
                function yOf(t) {
                    return 34 + (1 - (t - lo) / Math.max(1, hi - lo)) * 34;
                }
                WheelHandler {
                    onWheel: e => hours.contentX = Math.max(0, Math.min(hours.contentWidth - hours.width, hours.contentX - (e.angleDelta.y || e.angleDelta.x)))
                }
                Behavior on contentX {
                    NumberAnimation {
                        duration: 220
                        easing.type: Easing.OutCubic
                    }
                }

                Canvas {
                    id: curve
                    width: hours.contentWidth
                    height: hours.height
                    onPaint: {
                        const g = getContext("2d");
                        g.reset();
                        const l = hours.list;
                        if (l.length < 2)
                            return;
                        const pts = l.map((h, i) => [i * 54 + 27, hours.yOf(h.temp)]);
                        g.beginPath();
                        g.moveTo(pts[0][0], pts[0][1]);
                        for (let i = 1; i < pts.length; i++) {
                            const mx = (pts[i - 1][0] + pts[i][0]) / 2;
                            g.bezierCurveTo(mx, pts[i - 1][1], mx, pts[i][1], pts[i][0], pts[i][1]);
                        }
                        g.lineWidth = 2.5;
                        g.strokeStyle = Colors.primary;
                        g.stroke();
                        g.lineTo(pts[pts.length - 1][0], 74);
                        g.lineTo(pts[0][0], 74);
                        g.closePath();
                        const fill = g.createLinearGradient(0, 30, 0, 74);
                        fill.addColorStop(0, Qt.alpha(Colors.primary, 0.28));
                        fill.addColorStop(1, Qt.alpha(Colors.primary, 0));
                        g.fillStyle = fill;
                        g.fill();
                    }
                    Connections {
                        target: Weather
                        function onDataChanged() {
                            curve.requestPaint();
                        }
                    }
                    Connections {
                        target: Colors
                        function onPrimaryChanged() {
                            curve.requestPaint();
                        }
                    }
                    Component.onCompleted: requestPaint()
                }

                Repeater {
                    model: hours.list
                    delegate: Item {
                        id: hr
                        required property var modelData
                        required property int index
                        x: index * 54
                        width: 54
                        height: hours.height
                        Txt {
                            anchors.horizontalCenter: parent.horizontalCenter
                            y: hours.yOf(hr.modelData.temp) - 24
                            text: Math.round(hr.modelData.temp) + "°"
                            font.pixelSize: Theme.font.small
                            font.weight: Font.Bold
                        }
                        Rectangle {
                            anchors.horizontalCenter: parent.horizontalCenter
                            y: hours.yOf(hr.modelData.temp) - 4
                            width: 8
                            height: 8
                            radius: 4
                            color: hr.index === 0 ? Colors.primary : Colors.surface
                            border.width: 2
                            border.color: Colors.primary
                        }
                        Icon {
                            anchors.horizontalCenter: parent.horizontalCenter
                            y: 76
                            name: hr.modelData.icon
                            fill: 1
                            font.pixelSize: 18
                            color: hr.modelData.day ? Colors.textOnSurface : Colors.textOnSurfaceVariant
                        }
                        Txt {
                            anchors.horizontalCenter: parent.horizontalCenter
                            y: 98
                            text: hr.index === 0 ? "Now" : hr.modelData.time
                            font.pixelSize: 11
                            font.weight: hr.index === 0 ? Font.Bold : Font.Normal
                            color: Colors.textOnSurfaceVariant
                        }
                        Txt {
                            anchors.horizontalCenter: parent.horizontalCenter
                            y: 2
                            visible: (hr.modelData.pop ?? 0) >= 20
                            text: hr.modelData.pop + "%"
                            font.pixelSize: 10
                            font.weight: Font.Bold
                            color: "#5ec4e8"
                        }
                    }
                }
            }
        }

        RowLayout {
            visible: root.ok
            Layout.fillWidth: true
            spacing: 14

            ColumnLayout {
                Layout.preferredWidth: 1
                Layout.fillWidth: true
                Layout.alignment: Qt.AlignTop
                spacing: 2
                Txt {
                    text: "7 DAYS"
                    font.pixelSize: 11
                    font.weight: Font.Bold
                    font.letterSpacing: 1.2
                    color: Colors.textOnSurfaceVariant
                    Layout.leftMargin: 4
                    Layout.bottomMargin: 4
                }
                Repeater {
                    model: root.d?.days ?? []
                    delegate: Rectangle {
                        id: dayRow
                        required property var modelData
                        required property int index
                        Layout.fillWidth: true
                        implicitHeight: 34
                        radius: 12
                        color: index === 0 ? Qt.alpha(Colors.primary, 0.1) : rowHover.hovered ? Colors.surfaceContainerHigh : "transparent"
                        RowLayout {
                            anchors {
                                fill: parent
                                leftMargin: 8
                                rightMargin: 8
                            }
                            spacing: 6
                            Txt {
                                Layout.preferredWidth: 46
                                text: dayRow.modelData.name
                                font.weight: dayRow.index === 0 ? Font.Bold : Font.Normal
                            }
                            Icon {
                                name: dayRow.modelData.icon
                                fill: 1
                                font.pixelSize: 18
                            }
                            Txt {
                                Layout.preferredWidth: 30
                                text: (dayRow.modelData.pop ?? 0) >= 20 ? dayRow.modelData.pop + "%" : ""
                                font.pixelSize: 10
                                font.weight: Font.Bold
                                color: "#5ec4e8"
                            }
                            Txt {
                                Layout.preferredWidth: 28
                                horizontalAlignment: Text.AlignRight
                                text: root.deg(dayRow.modelData.min)
                                color: Colors.textOnSurfaceVariant
                            }
                            Item {
                                Layout.fillWidth: true
                                implicitHeight: 6
                                Rectangle {
                                    anchors.fill: parent
                                    radius: 3
                                    color: Colors.surfaceContainerHighest
                                }
                                Rectangle {
                                    readonly property real span: Math.max(1, root.maxWeek - root.minWeek)
                                    x: parent.width * (dayRow.modelData.min - root.minWeek) / span
                                    width: Math.max(6, parent.width * (dayRow.modelData.max - dayRow.modelData.min) / span)
                                    height: parent.height
                                    radius: 3
                                    gradient: Gradient {
                                        orientation: Gradient.Horizontal
                                        GradientStop {
                                            position: 0
                                            color: root.tempColor(dayRow.modelData.min)
                                        }
                                        GradientStop {
                                            position: 1
                                            color: root.tempColor(dayRow.modelData.max)
                                        }
                                    }
                                }
                                Rectangle {
                                    visible: dayRow.index === 0
                                    readonly property real span: Math.max(1, root.maxWeek - root.minWeek)
                                    x: parent.width * Math.max(0, Math.min(1, ((root.now?.temp ?? 0) - root.minWeek) / span)) - width / 2
                                    anchors.verticalCenter: parent.verticalCenter
                                    width: 10
                                    height: 10
                                    radius: 5
                                    color: "white"
                                    border.width: 2
                                    border.color: Colors.surface
                                }
                            }
                            Txt {
                                Layout.preferredWidth: 28
                                text: root.deg(dayRow.modelData.max)
                                font.weight: Font.Bold
                            }
                        }
                        HoverHandler {
                            id: rowHover
                        }
                    }
                }
            }

            GridLayout {
                Layout.preferredWidth: 1
                Layout.fillWidth: true
                Layout.alignment: Qt.AlignTop
                columns: 2
                rowSpacing: 8
                columnSpacing: 8

                Tile {
                    title: "WIND"
                    value: root.now ? Math.round(root.now.wind) + " " + root.d.speed : ""
                    note: root.now ? root.compass(root.now.windDir) + " · gusts " + Math.round(root.now.gusts) : ""
                    Item {
                        anchors {
                            right: parent.right
                            top: parent.top
                            margins: 10
                        }
                        width: 34
                        height: 34
                        Rectangle {
                            anchors.fill: parent
                            radius: 17
                            color: "transparent"
                            border.width: 1.5
                            border.color: Colors.outlineVariant
                        }
                        Icon {
                            anchors.centerIn: parent
                            name: "navigation"
                            fill: 1
                            font.pixelSize: 18
                            color: Colors.primary
                            rotation: (root.now?.windDir ?? 0) + 180
                            Behavior on rotation {
                                Anim {
                                    type: "island"
                                }
                            }
                        }
                    }
                }

                Tile {
                    title: "HUMIDITY"
                    value: root.now ? root.now.humidity + "%" : ""
                    note: (root.now?.humidity ?? 0) > 70 ? "Damp" : (root.now?.humidity ?? 0) < 30 ? "Dry" : "Comfortable"
                    Rectangle {
                        anchors {
                            right: parent.right
                            top: parent.top
                            bottom: parent.bottom
                            margins: 12
                        }
                        width: 8
                        radius: 4
                        color: Colors.surfaceContainerHighest
                        Rectangle {
                            anchors.bottom: parent.bottom
                            width: parent.width
                            height: parent.height * (root.now?.humidity ?? 0) / 100
                            radius: 4
                            color: "#5ec4e8"
                        }
                    }
                }

                Tile {
                    title: "UV INDEX"
                    value: root.now ? Math.round(root.d.days[0].uv ?? 0) + "" : ""
                    note: root.uvLabel(root.d?.days?.[0]?.uv ?? 0) + " today"
                    Item {
                        anchors {
                            right: parent.right
                            top: parent.top
                            margins: 14
                            topMargin: 34
                        }
                        width: 50
                        height: 6
                        Rectangle {
                            anchors.fill: parent
                            radius: 3
                            gradient: Gradient {
                                orientation: Gradient.Horizontal
                                GradientStop {
                                    position: 0
                                    color: "#7ed6a7"
                                }
                                GradientStop {
                                    position: 0.35
                                    color: "#ffd54f"
                                }
                                GradientStop {
                                    position: 0.65
                                    color: "#ff8a65"
                                }
                                GradientStop {
                                    position: 1
                                    color: "#ba68c8"
                                }
                            }
                        }
                        Rectangle {
                            x: parent.width * Math.min(1, (root.d?.days?.[0]?.uv ?? 0) / 11) - width / 2
                            anchors.verticalCenter: parent.verticalCenter
                            width: 10
                            height: 10
                            radius: 5
                            color: "white"
                            border.width: 2
                            border.color: Colors.surface
                        }
                    }
                }

                Tile {
                    title: "SUN"
                    value: root.sunProgress > 0 && root.sunProgress < 1 ? "↓ " + (root.d?.days?.[0]?.sunset ?? "") : "↑ " + (root.d?.days?.[0]?.sunrise ?? "")
                    note: root.sunProgress > 0 && root.sunProgress < 1 ? "sunset" : "sunrise"
                    Canvas {
                        id: arc
                        anchors {
                            right: parent.right
                            top: parent.top
                            margins: 10
                        }
                        width: 56
                        height: 34
                        onPaint: {
                            const g = getContext("2d");
                            g.reset();
                            const cx = width / 2, cy = height - 3, r = width / 2 - 4;
                            g.beginPath();
                            g.arc(cx, cy, r, Math.PI, 0);
                            g.lineWidth = 2;
                            g.setLineDash([3, 3]);
                            g.strokeStyle = Colors.outlineVariant;
                            g.stroke();
                            g.setLineDash([]);
                            const a = Math.PI + Math.PI * root.sunProgress;
                            g.beginPath();
                            g.arc(cx + r * Math.cos(a), cy + r * Math.sin(a), 5, 0, 2 * Math.PI);
                            g.fillStyle = "#ffd54f";
                            g.fill();
                        }
                        Connections {
                            target: Weather
                            function onDataChanged() {
                                arc.requestPaint();
                            }
                        }
                        Component.onCompleted: requestPaint()
                    }
                }

                Tile {
                    title: "PRESSURE"
                    value: root.now ? Math.round(root.now.pressure) + " hPa" : ""
                    note: (root.now?.pressure ?? 1013) > 1020 ? "High · settled" : (root.now?.pressure ?? 1013) < 1005 ? "Low · unsettled" : "Normal"
                }

                Tile {
                    title: "VISIBILITY"
                    value: root.now?.visibility !== null && root.now?.visibility !== undefined ? root.now.visibility + (root.imperial ? " mi" : " km") : "–"
                    note: (root.now?.visibility ?? 10) >= 10 ? "Clear view" : (root.now?.visibility ?? 10) >= 4 ? "Hazy" : "Poor"
                }
            }
        }

        RowLayout {
            visible: root.ok
            Layout.fillWidth: true
            spacing: 6
            Icon {
                name: root.d?.stale ? "cloud_off" : "public"
                font.pixelSize: 15
                color: Colors.textOnSurfaceVariant
            }
            Txt {
                Layout.fillWidth: true
                text: root.d?.stale ? "Offline · showing the last forecast (" + root.updatedText + ")" : "Open-Meteo · " + root.updatedText
                font.pixelSize: Theme.font.small
                color: Colors.textOnSurfaceVariant
                elide: Text.ElideRight
            }
            IconButton {
                size: 30
                icon: "refresh"
                rotation: Weather.loading ? 360 : 0
                Behavior on rotation {
                    NumberAnimation {
                        duration: 800
                    }
                }
                onClicked: Weather.refresh(true)
            }
            IconButton {
                size: 30
                icon: "settings"
                onClicked: root.openSettings("region")
            }
        }
    }

    component Tile: Rectangle {
        id: tile
        property string title
        property string value
        property string note
        Layout.fillWidth: true
        implicitHeight: 74
        radius: 18
        color: Colors.surfaceContainerHigh
        Column {
            anchors {
                left: parent.left
                top: parent.top
                margins: 12
            }
            spacing: 2
            Txt {
                text: tile.title
                font.pixelSize: 10
                font.weight: Font.Bold
                font.letterSpacing: 1
                color: Colors.textOnSurfaceVariant
            }
            Txt {
                text: tile.value
                font.pixelSize: Theme.font.large
                font.weight: Font.Bold
            }
            Txt {
                text: tile.note
                font.pixelSize: 11
                color: Colors.textOnSurfaceVariant
            }
        }
    }

    component Pill: Rectangle {
        id: pill
        property string icon
        property string label
        signal clicked
        implicitWidth: pillRow.implicitWidth + 26
        implicitHeight: 38
        radius: 19
        color: pillHover.hovered ? Colors.secondaryContainer : Colors.surfaceContainerHigh
        Row {
            id: pillRow
            anchors.centerIn: parent
            spacing: 6
            Icon {
                anchors.verticalCenter: parent.verticalCenter
                name: pill.icon
                font.pixelSize: 17
            }
            Txt {
                anchors.verticalCenter: parent.verticalCenter
                text: pill.label
                font.weight: Font.DemiBold
            }
        }
        HoverHandler {
            id: pillHover
            cursorShape: Qt.PointingHandCursor
        }
        TapHandler {
            gesturePolicy: TapHandler.ReleaseWithinBounds
            onTapped: pill.clicked()
        }
    }
}
