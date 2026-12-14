//@ pragma UseQApplication
import Quickshell
import Quickshell.Io
import Quickshell.Hyprland
import Quickshell.Wayland
import QtQuick
import "components"
import "modules"
import "modules/launcher"
import "modules/settings"
import "modules/lock"
import "modules/capture"
import "modules/gallery"
import "modules/monitor"
import "services"
import "theme"

ShellRoot {
    readonly property var startServices: [Look, Rgb, Night, Display]

    readonly property bool gameMode: GameMode.enabled
    readonly property bool capturing: Capture.recording || Capture.replayOn
    readonly property bool idleOn: Idle.caffeine || Lock.locked

    component Side: PanelWindow {
        visible: Theme.frame.on
        WlrLayershell.namespace: "quickshell:frame-side"
        exclusiveZone: Theme.frame.size
        implicitWidth: Math.max(1, Theme.frame.size)
        implicitHeight: Math.max(1, Theme.frame.size)
        mask: Region {}
        color: "transparent"
    }

    IpcHandler {
        target: "wallpaper"
        function set(path: string): void {
            Wallpaper.set(path);
        }
        function random(): void {
            Wallpaper.wanted += 1;
            Wallpaper.random();
            Wallpaper.wanted -= 1;
        }
        function get(): string {
            return Wallpaper.path;
        }

        function pick(): void {
            Config.launcher.wallStyle === "gallery" ? Bus.openGallery() : Bus.openLauncher(">wall ");
        }
        function gallery(): void {
            Bus.toggleGallery();
        }
        function galleryClose(): void {
            Bus.closeGallery();
        }
    }

    IpcHandler {
        target: "launcher"
        function toggle(): void {
            Bus.toggleLauncher();
        }
        function open(): void {
            Bus.openLauncher("");
        }

        function search(text: string): void {
            Bus.openLauncher(text);
        }

        function wallMove(d: int): void {
            Launcher.wallMove(d);
        }
        function wallApply(): void {
            Launcher.wallApply();
        }
        function wallFocused(): string {
            return Launcher.wallFocused?.id ?? "";
        }
    }

    IpcHandler {
        target: "settings"
        function open(page: string): void {
            Bus.openSettings(page);
        }
        function close(): void {
            Bus.closeSettings();
        }
        function toggle(): void {
            Bus.toggleSettings();
        }
    }

    IpcHandler {
        target: "volume"
        function up(): void {
            Audio.step(Config.sound.step / 100);
        }
        function down(): void {
            Audio.step(-Config.sound.step / 100);
        }
        function mute(): void {
            Audio.toggleMute();
        }
        function mic(): void {
            Audio.toggleMic();
        }
        function set(percent: int): void {
            Audio.setVolume(percent / 100);
        }
        function get(): string {
            return Audio.percent + (Audio.muted ? " muted" : "");
        }
    }

    LazyLoader {
        active: Lock.locked || Lock.preview || Idle.warning
        LockScreen {}
    }

    property var captureReq: null
    Connections {
        target: Capture
        function onOpenRequested(mode, video) {
            captureReq = {
                mode: mode,
                video: video
            };
        }
    }
    LazyLoader {
        active: captureReq !== null
        CaptureOverlay {
            startMode: captureReq?.mode ?? "region"
            startVideo: captureReq?.video ?? false
            onClosed: Qt.callLater(() => captureReq = null)
        }
    }

    LazyLoader {
        active: Sys.open
        MonitorWindow {
            visible: true
            onFinished: Sys.open = false
        }
    }

    LazyLoader {
        active: Bus.galleryOpen
        WallGallery {
            onFinished: Bus.galleryOpen = false
        }
    }

    LazyLoader {
        active: Capture.countdown > 0
        PanelWindow {
            screen: Quickshell.screens.find(s => s.name === Hypr.focusedOutput) ?? Quickshell.screens[0]
            implicitWidth: 180
            implicitHeight: 180
            exclusionMode: ExclusionMode.Ignore
            color: "transparent"
            WlrLayershell.layer: WlrLayer.Overlay
            WlrLayershell.namespace: "bar-countdown"
            mask: Region {}
            Rectangle {
                anchors.fill: parent
                radius: width / 2
                color: Colors.surfaceContainerHigh
                opacity: 0.92
                Txt {
                    anchors.centerIn: parent
                    text: Capture.countdown
                    font.pixelSize: 84
                    font.weight: Font.Black
                    color: Colors.primary
                }
            }
        }
    }

    LazyLoader {
        active: Bus.settingsOpen
        SettingsWindow {
            startPage: Bus.settingsPage
            onDismissed: Bus.closeSettings()
        }
    }

    IpcHandler {
        target: "media"
        function toggle(): void {
            Bus.toggleDrawer();
        }
        function lyrics(): void {
            Bus.toggleLyrics();
        }

        function status(): string {
            return JSON.stringify({
                                      shown: Bus.drawerShown,
                                      lyrics: Bus.drawerLyrics,
                                      playing: Media.playing,
                                      cava: Cava.on,
                                      wanted: Cava.wanted
                                  });
        }
        function playPause(): void {
            Media.togglePlaying();
        }
        function next(): void {
            Media.next();
        }
        function previous(): void {
            Media.previous();
        }
        function cyclePlayer(): void {
            Media.select((Media.playerIndex + 1) % Math.max(1, Media.players.length));
        }
    }

    IpcHandler {
        target: "quick"
        function toggle(): void {
            Bus.toggleQuick();
        }
        function power(): void {
            Bus.togglePower();
        }
        function page(name: string): void {
            Bus.quickPage(name);
        }
        function hypr(): string {
            return JSON.stringify({
                                      ws: Hypr.focusedId,
                                      occ: Hypr.occupied,
                                      app: Hypr.appName,
                                      id: Hypr.appId,
                                      title: Hypr.title,
                                      win: !!Hypr.window
                                  });
        }
        function go(id: int): void {
            Hypr.go(id);
        }

        function windowMenu(): void {
            Bus.windowMenu();
        }
    }

    Variants {
        model: Quickshell.screens

        Scope {
            id: perScreen
            required property var modelData
            // Panels and pop-ups go to one screen: the one holding a panel, else the focused one
            readonly property string name: modelData.name
            readonly property string target: {
                const names = Quickshell.screens.map(x => x.name);
                // a held screen that's gone (tablet switched off) no longer counts
                const held = names.includes(Bus.screen) ? Bus.screen : "";
                return held || (names.includes(Hypr.focusedOutput) ? Hypr.focusedOutput : (names[0] ?? ""));
            }
            readonly property bool here: name === target

            PanelWindow {
                screen: perScreen.modelData
                WlrLayershell.layer: WlrLayer.Background
                WlrLayershell.namespace: "quickshell:wallpaper"
                anchors {
                    top: true
                    bottom: true
                    left: true
                    right: true
                }
                exclusionMode: ExclusionMode.Ignore
                mask: Region {}
                color: "transparent"
                WallpaperLayer {
                    anchors.fill: parent
                }
            }

            PanelWindow {
                id: shellWindow
                screen: perScreen.modelData
                WlrLayershell.namespace: "quickshell:shell"

                readonly property bool typing: surface.launcher.shown || (surface.quick.shown && (surface.quick.page === "wall" || surface.quick.page === "calendar"))
                                               || surface.sheet.shown || surface.clipBoard.shown || surface.emoji.shown
                // While a panel is open here, this screen keeps shortcuts and pop-ups
                readonly property bool holding: surface.launcher.shown || surface.quick.shown || surface.sheet.shown || surface.winMenu.shown
                                                || surface.clipBoard.shown || surface.emoji.shown
                onHoldingChanged: {
                    if (holding)
                        Bus.screen = perScreen.name;
                    else if (Bus.screen === perScreen.name)
                        Bus.screen = "";
                }
                WlrLayershell.keyboardFocus: typing ? WlrKeyboardFocus.OnDemand : WlrKeyboardFocus.None
                anchors {
                    top: true
                    bottom: true
                    left: true
                    right: true
                }
                exclusionMode: ExclusionMode.Ignore
                color: "transparent"
                mask: Region {
                    Region {
                        item: surface.bar.leftItem
                    }
                    Region {
                        item: surface.bar.centerItem
                    }
                    Region {
                        item: surface.bar.rightItem
                    }
                    Region {
                        item: surface.drawer.edgeItem
                    }
                    Region {
                        item: surface.drawer.cardItem
                    }
                    Region {
                        item: surface.launcher.edgeItem
                    }
                    Region {
                        item: surface.launcher.panelItem
                    }
                    Region {
                        item: surface.quick.panelItem.visible ? surface.quick.panelItem : null
                    }
                    Region {
                        item: surface.toasts.panelItem.visible ? surface.toasts.panelItem : null
                    }
                    Region {
                        item: surface.winMenu.panelItem.visible ? surface.winMenu.panelItem : null
                    }
                    Region {
                        item: surface.sheet.panelItem.visible ? surface.sheet.panelItem : null
                    }
                    Region {
                        item: surface.clipBoard.panelItem.visible ? surface.clipBoard.panelItem : null
                    }
                    Region {
                        item: surface.emoji.panelItem.visible ? surface.emoji.panelItem : null
                    }
                }

                ShellSurface {
                    id: surface
                    anchors.fill: parent

                    here: perScreen.here
                    // Each bar shows its own screen's workspace
                    bar.workspace: Hyprland.monitors.values.find(m => m.name === perScreen.name)?.activeWorkspace?.id ?? Hypr.focusedId
                    bar.occupied: Hypr.occupied
                    bar.appName: Hypr.appName
                    bar.windowTitle: Hypr.title
                    bar.unread: Notifs.unread
                    bar.volume: Audio.percent
                    bar.muted: Audio.muted
                    bar.battery: Power.percent
                    bar.charging: Power.charging
                    bar.hasBattery: Power.hasBattery
                    bar.wifiLevel: !Wifi.enabled ? 0 : !Wifi.connected ? -1 : Math.max(1, Math.ceil(Wifi.strength(Wifi.network) * 3))
                    bar.wired: Ethernet.connected
                    bar.bluetooth: Bt.available && Bt.enabled
                    bar.btConnected: Bt.connected
                    bar.quickOpen: surface.quick.shown && surface.quick.page === "quick"
                    bar.openPage: surface.quick.shown ? surface.quick.page : ""
                    bar.clockPage: surface.quick.shown ? surface.quick.page : ""
                    bar.powerOpen: surface.quick.shown && surface.quick.page === "power"
                }
                Timer {
                    id: pageSettle
                    interval: surface.quick.shown ? 110 : 0
                    onTriggered: if (surface.bar.rightItem.quickZone && surface.bar.rightItem.hoverPage)
                                     surface.quick.islandHover(true, surface.bar.rightItem.hoverPage)
                }
                Connections {
                    target: surface.bar.rightItem
                    function onHoverPageChanged() {
                        if (surface.bar.rightItem.quickZone && surface.bar.rightItem.hoverPage)
                            pageSettle.restart();
                    }
                }
                Connections {
                    target: surface.bar
                    function onSettingsClicked() {
                        Bus.toggleSettings();
                    }
                    function onWorkspaceActivated(id) {
                        Hypr.go(id);
                    }
                    function onWorkspaceScrolled(d) {
                        Hypr.step(d);
                    }
                    function onStatusHovered(on) {
                        surface.quick.islandHover(on, surface.bar.rightItem.hoverPage || "quick");
                    }
                    function onStatusClicked() {
                        surface.quick.islandPressed(surface.bar.rightItem.hoverPage || "quick");
                    }
                    function onPowerHovered(on) {
                        surface.quick.islandHover(on, "power");
                    }
                    function onLauncherClicked() {
                        surface.launcher.toggle();
                    }
                    function onPowerClicked() {
                        surface.quick.islandPressed("power");
                    }
                    function onClockClicked() {
                        surface.quick.islandPressed("calendar");
                    }
                    function onWeatherClicked() {
                        surface.quick.islandPressed("weather");
                    }
                    function onNotificationsClicked() {
                        surface.sheet.toggle();
                    }
                    function onTitleClicked(x) {
                        surface.winMenu.toggle(x);
                    }
                    function onHiddenClicked() {
                        surface.winMenu.toggle(surface.bar.leftItem.width - 120);
                    }
                }
                Binding {
                    target: Bus
                    property: "drawerShown"
                    value: surface.drawer.shown
                }
                Binding {
                    target: Bus
                    property: "drawerLyrics"
                    value: surface.drawer.lyrics
                }
                Connections {
                    target: Bus
                    enabled: perScreen.here
                    function onToggleDrawer() {
                        surface.drawer.toggle();
                    }
                    function onToggleLyrics() {
                        surface.drawer.toggleLyrics();
                    }
                    function onToggleLauncher() {
                        surface.launcher.toggle();
                    }

                    function onToggleQuick() {
                        surface.quick.islandPressed("quick");
                    }
                    function onTogglePower() {
                        surface.quick.islandPressed("power");
                    }
                    function onQuickPage(name) {
                        surface.quick.islandPressed(name);
                    }
                    function onWindowMenu() {
                        surface.winMenu.toggle(surface.bar.leftItem.width - 200);
                    }
                    function onOpenLauncher(text) {
                        if (surface.launcher.shown)
                            Launcher.query = text;
                        else {
                            Launcher.pendingQuery = text;
                            surface.launcher.openPinned();
                        }
                    }
                }

                HyprlandFocusGrab {
                    active: surface.quick.pinned
                    windows: [shellWindow]
                    onCleared: surface.quick.close()
                }

                function wallHandoff() {
                    if (Launcher.wallMode && Config.launcher.wallStyle === "gallery" && surface.launcher.shown) {
                        Launcher.query = "";
                        surface.launcher.close();
                        Bus.openGallery();
                        return;
                    }
                    if (!Launcher.wallMode || Config.launcher.wallStyle !== "clock" || !surface.launcher.shown)
                        return;
                    surface.quick.openWall();
                    surface.launcher.close();
                }
                Connections {
                    target: Launcher
                    function onWallModeChanged() {
                        Qt.callLater(shellWindow.wallHandoff);
                    }

                    function onClipModeChanged() {
                        if (!Launcher.clipMode || !surface.launcher.shown)
                            return;
                        Qt.callLater(() => {
                            Launcher.query = "";
                            surface.launcher.close();
                            Clip.open = true;
                        });
                    }
                }
                Connections {
                    target: surface.launcher
                    function onShownChanged() {
                        Qt.callLater(shellWindow.wallHandoff);

                        if (!surface.launcher.shown && Launcher.wallMode && !(surface.quick.shown && surface.quick.page === "wall"))
                            Launcher.query = "";
                    }
                }
                Connections {
                    target: Notifs
                    enabled: perScreen.here
                    function onCentreRequested() {
                        surface.sheet.toggle();
                    }
                }

                Connections {
                    target: Clip
                    function onOpenChanged() {
                        if (Clip.open) {
                            Emoji.open = false;
                            surface.launcher.close();
                            surface.sheet.close();
                            surface.quick.close();
                        }
                    }
                }
                Connections {
                    target: Emoji
                    function onOpenChanged() {
                        if (Emoji.open) {
                            Clip.open = false;
                            surface.launcher.close();
                            surface.sheet.close();
                            surface.quick.close();
                        }
                    }
                }
                Connections {
                    target: surface.sheet
                    function onOpenChanged() {
                        if (surface.sheet.open) {
                            Clip.open = false;
                            Emoji.open = false;
                            surface.launcher.close();
                            surface.quick.close();
                        }
                    }
                }
                Connections {
                    target: surface.launcher
                    function onShownChanged() {
                        if (surface.launcher.shown) {
                            Clip.open = false;
                            Emoji.open = false;
                            surface.sheet.close();
                        }
                    }
                }

                Connections {
                    target: surface.quick
                    function onShownChanged() {
                        if (surface.quick.shown) {
                            Clip.open = false;
                            Emoji.open = false;
                            surface.sheet.close();
                        }
                    }
                }

                HyprlandFocusGrab {
                    active: surface.sheet.shown
                    windows: [shellWindow]
                    onCleared: surface.sheet.close()
                }
                HyprlandFocusGrab {
                    active: surface.clipBoard.shown
                    windows: [shellWindow]
                    onCleared: Clip.open = false
                }
                HyprlandFocusGrab {
                    active: surface.emoji.shown
                    windows: [shellWindow]
                    onCleared: Emoji.open = false
                }

                HyprlandFocusGrab {
                    active: surface.winMenu.shown
                    windows: [shellWindow]
                    onCleared: surface.winMenu.close()
                }

                HyprlandFocusGrab {
                    active: surface.launcher.shown && surface.launcher.engaged
                    windows: [shellWindow]
                    onCleared: surface.launcher.close()
                }
            }

            Side {
                screen: perScreen.modelData
                anchors {
                    left: true
                    top: true
                    bottom: true
                }
            }
            Side {
                screen: perScreen.modelData
                anchors {
                    right: true
                    top: true
                    bottom: true
                }
            }
            Side {
                screen: perScreen.modelData
                anchors {
                    bottom: true
                    left: true
                    right: true
                }
            }
            PanelWindow {
                screen: perScreen.modelData
                WlrLayershell.namespace: "quickshell:shell-top"
                anchors {
                    top: true
                    left: true
                    right: true
                }
                implicitHeight: Theme.reserveTop
                exclusiveZone: Theme.reserveTop
                mask: Region {}
                color: "transparent"
            }
        }
    }
}
