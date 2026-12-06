import QtQuick
import QtQuick.Shapes

Item {
    id: root
    property real size: 22
    property bool mono: false
    property color monoColor: "white"
    readonly property color light: "#7ebae4"
    readonly property color dark: "#5277c3"

    implicitWidth: size
    implicitHeight: size

    Shape {
        width: 100
        height: 100
        scale: root.size / 100
        transformOrigin: Item.TopLeft
        preferredRendererType: Shape.CurveRenderer

        ShapePath {
            fillColor: root.mono ? root.monoColor : root.light
            strokeColor: "transparent"
            strokeWidth: -1
            PathSvg {
                path: "M 30.51 51.09 L 54.88 93.29 L 43.68 93.40 L 37.18 82.06 L 30.63 93.34 L 25.06 93.34 L 22.21 88.41 L 31.55 72.37 L 24.92 60.84 Z"
            }
        }
        ShapePath {
            fillColor: root.mono ? root.monoColor : root.dark
            strokeColor: "transparent"
            strokeWidth: -1
            PathSvg {
                path: "M 39.31 33.67 L 14.94 75.87 L 9.26 66.23 L 15.82 54.92 L 2.78 54.89 L 0.00 50.07 L 2.84 45.14 L 21.40 45.20 L 28.08 33.70 Z"
            }
        }
        ShapePath {
            fillColor: root.mono ? root.monoColor : root.light
            strokeColor: "transparent"
            strokeWidth: -1
            PathSvg {
                path: "M 58.80 32.58 L 10.07 32.58 L 15.57 22.83 L 28.65 22.86 L 22.15 11.55 L 24.94 6.73 L 30.63 6.73 L 39.86 22.84 L 53.16 22.86 Z"
            }
        }
        ShapePath {
            fillColor: root.mono ? root.monoColor : root.dark
            strokeColor: "transparent"
            strokeWidth: -1
            PathSvg {
                path: "M 69.49 48.91 L 45.12 6.71 L 56.32 6.60 L 62.82 17.94 L 69.37 6.66 L 74.94 6.66 L 77.79 11.59 L 68.45 27.63 L 75.08 39.16 Z"
            }
        }
        ShapePath {
            fillColor: root.mono ? root.monoColor : root.light
            strokeColor: "transparent"
            strokeWidth: -1
            PathSvg {
                path: "M 60.69 66.33 L 85.06 24.13 L 90.74 33.77 L 84.18 45.08 L 97.22 45.11 L 100.00 49.93 L 97.16 54.86 L 78.60 54.80 L 71.92 66.30 Z"
            }
        }
        ShapePath {
            fillColor: root.mono ? root.monoColor : root.dark
            strokeColor: "transparent"
            strokeWidth: -1
            PathSvg {
                path: "M 41.20 67.42 L 89.93 67.42 L 84.43 77.17 L 71.35 77.14 L 77.85 88.45 L 75.06 93.27 L 69.37 93.27 L 60.14 77.16 L 46.84 77.14 Z"
            }
        }
    }
}
