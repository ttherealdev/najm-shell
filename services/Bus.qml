pragma Singleton
import QtQuick
import Quickshell

Singleton {
    id: root

    // With more than one screen: the screen that has a panel open. Shortcuts and pop-ups go there;
    // empty when nothing is open, and then the focused screen gets them.
    property string screen: ""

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
    signal quickPage(string name)

    property bool galleryOpen: false
    signal closeGallery
    function openGallery() {
        galleryOpen = true;
    }
    function toggleGallery() {
        if (galleryOpen)
            closeGallery();
        else
            galleryOpen = true;
    }

    signal windowMenu

    signal toggleLauncher
    signal openLauncher(string text)
}
