pragma Singleton
import QtQuick
import Quickshell

Singleton {
    id: root

    property bool settingsOpen: false
    property string settingsPage: ""
    property string lastSettingsPage: ""
    function openSettings(page) {
        settingsPage = "";
        settingsPage = page ?? "";
        settingsOpen = true;
    }
    function toggleSettings() {
        settingsOpen = !settingsOpen;
    }
    function closeSettings() {
        settingsOpen = false;
    }

    signal toggleDrawer
    signal toggleLyrics
    property bool drawerShown: false
    property bool drawerLyrics: false

    signal toggleQuick
    signal togglePower

    property bool galleryOpen: false
    function openGallery() {
        galleryOpen = true;
    }

    signal windowMenu

    signal toggleLauncher
    signal openLauncher(string text)
}
