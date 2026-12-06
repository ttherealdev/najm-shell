import QtQuick
import "../theme"

NumberAnimation {
    property string type: "standard"
    duration: type === "island" ? Theme.anim.island : type === "fast" ? Theme.anim.fast : Theme.anim.medium
    easing.type: type === "island" ? Easing.OutBack : Easing.BezierSpline
    easing.overshoot: Theme.anim.overshoot
    easing.bezierCurve: type === "emphasized" ? Theme.anim.emphasizedDecel : Theme.anim.standard
}
