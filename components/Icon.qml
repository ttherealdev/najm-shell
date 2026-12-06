import QtQuick
import "../theme"

Text {
    property string name
    property real fill: 0
    text: name
    color: Colors.textOnSurface
    font.family: Theme.font.icons
    font.pixelSize: Theme.button.iconSize
    font.variableAxes: ({
                            "FILL": fill
                        })
    verticalAlignment: Text.AlignVCenter
    horizontalAlignment: Text.AlignHCenter
    renderType: Text.CurveRendering
}
