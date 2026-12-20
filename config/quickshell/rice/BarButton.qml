import QtQuick
import "Theme.js" as Theme
import "Config.js" as Config
import "Utils.js" as Utils

// Botão compacto e reutilizável da barra (ícone Nerd Font + rótulo opcional).
Rectangle {
    id: root

    property string glyph: ""
    property string label: ""
    property bool active: false
    property bool danger: false
    property string tooltip: ""

    property int iconSize: Config.iconSize
    property int labelSize: Config.fontSize
    property int horizontalPadding: 8
    property int buttonHeight: 28

    property color fg: danger
        ? Theme.error
        : (active ? Theme.onPrimaryContainer : (mouse.containsMouse ? Theme.primary : Theme.onSurface))
    property color bg: active
        ? Utils.alpha(Theme.primaryContainer, 0.9)
        : (mouse.containsMouse ? Utils.alpha(danger ? Theme.error : Theme.primary, 0.14) : "transparent")

    signal clicked()
    signal secondaryClicked()
    signal wheeled(int delta)

    implicitHeight: buttonHeight
    implicitWidth: row.implicitWidth + horizontalPadding * 2
    radius: 9
    color: bg

    Behavior on color { ColorAnimation { duration: 90 } }

    Row {
        id: row
        anchors.centerIn: parent
        spacing: 6

        Text {
            visible: root.glyph !== ""
            text: root.glyph
            font.family: Config.iconFontFamily
            font.pixelSize: root.iconSize
            color: root.fg
            height: 20
            verticalAlignment: Text.AlignVCenter
        }
        Text {
            visible: root.label !== ""
            text: root.label
            font.family: Config.fontFamily
            font.pixelSize: root.labelSize
            font.weight: Font.Medium
            color: root.fg
            height: 20
            verticalAlignment: Text.AlignVCenter
        }
    }

    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        acceptedButtons: Qt.LeftButton | Qt.RightButton
        onClicked: (m) => {
            if (m.button === Qt.LeftButton)
                root.clicked();
            else
                root.secondaryClicked();
        }
        onWheel: (w) => root.wheeled(w.angleDelta.y)
    }
}
