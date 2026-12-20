import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import "Theme.js" as Theme
import "Config.js" as Config
import "Utils.js" as Utils

// Menu de energia (bloquear, suspender, sair, reiniciar, desligar).
PanelWindow {
    id: root

    property bool opened: false
    property real reveal: 0
    property int selected: 0

    readonly property var actions: [
        { glyph: "󰌾", label: "Bloquear",   cmd: "loginctl lock-session" },
        { glyph: "󰒲", label: "Suspender",  cmd: "systemctl suspend" },
        { glyph: "󰍃", label: "Sair",       cmd: "hyprctl dispatch 'hl.dsp.exit()'" },
        { glyph: "󰜉", label: "Reiniciar",  cmd: "systemctl reboot" },
        { glyph: "󰐥", label: "Desligar",   cmd: "systemctl poweroff" }
    ]

    visible: opened
    color: "transparent"
    anchors {
        top: true
        bottom: true
        left: true
        right: true
    }
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "rice-powermenu"
    WlrLayershell.keyboardFocus: opened ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
    focusable: opened

    function toggle() { if (opened) close(); else open(); }
    function open() {
        if (opened) return;
        selected = 0;
        opened = true;
        reveal = 0;
        openAnim.restart();
        focusTimer.restart();
    }
    function close() {
        if (!opened) return;
        opened = false;
        keyCatcher.focus = false;
    }
    function activate(i) {
        if (i < 0 || i >= actions.length) return;
        var cmd = actions[i].cmd;
        close();
        Quickshell.execDetached(["bash", "-c", cmd]);
    }

    IpcHandler {
        target: "powermenu"
        function toggle(): void { root.toggle(); }
        function open(): void { root.open(); }
        function close(): void { root.close(); }
    }

    NumberAnimation {
        id: openAnim
        target: root
        property: "reveal"
        from: 0
        to: 1
        duration: 130
        easing.type: Easing.OutCubic
    }
    Timer {
        id: focusTimer
        interval: 40
        repeat: false
        onTriggered: { if (root.opened) keyCatcher.forceActiveFocus(); }
    }

    Rectangle {
        anchors.fill: parent
        color: Utils.alpha(Theme.scrim, 0.5 * root.reveal)
        MouseArea {
            anchors.fill: parent
            onClicked: root.close()
        }
    }

    Item {
        id: keyCatcher
        anchors.fill: parent
        focus: root.opened

        Keys.onPressed: (event) => {
            if (event.key === Qt.Key_Escape) {
                root.close();
                event.accepted = true;
            } else if (event.key === Qt.Key_Left || event.key === Qt.Key_Up || (event.key === Qt.Key_Tab && (event.modifiers & Qt.ShiftModifier))) {
                root.selected = (root.selected + root.actions.length - 1) % root.actions.length;
                event.accepted = true;
            } else if (event.key === Qt.Key_Right || event.key === Qt.Key_Down || event.key === Qt.Key_Tab) {
                root.selected = (root.selected + 1) % root.actions.length;
                event.accepted = true;
            } else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter || event.key === Qt.Key_Space) {
                root.activate(root.selected);
                event.accepted = true;
            }
        }

        Rectangle {
            id: card
            anchors.centerIn: parent
            implicitWidth: cardRow.implicitWidth + 40
            implicitHeight: cardCol.implicitHeight + 32
            radius: 20
            color: Utils.alpha(Theme.surfaceContainerHigh, 0.90)
            border.width: 1
            border.color: Utils.alpha(Theme.primary, 0.35)
            opacity: root.reveal
            scale: 0.96 + 0.04 * root.reveal

            MouseArea {
                anchors.fill: parent
                acceptedButtons: Qt.AllButtons
            }

            Column {
                id: cardCol
                x: 20
                y: 16
                spacing: 14

                Text {
                    text: "Energia"
                    font.family: Config.fontFamily
                    font.pixelSize: 14
                    font.weight: Font.DemiBold
                    color: Utils.alpha(Theme.onSurfaceVariant, 0.9)
                    leftPadding: 4
                }

                Row {
                    id: cardRow
                    spacing: 10

                    Repeater {
                        model: root.actions
                        delegate: Rectangle {
                            id: actionBtn
                            property bool hovered: actionMouse.containsMouse
                            readonly property bool isSelected: index === root.selected

                            width: 92
                            height: 94
                            radius: 16
                            color: isSelected
                                ? Utils.alpha(Theme.primaryContainer, 0.95)
                                : (hovered ? Utils.alpha(Theme.primary, 0.16) : Utils.alpha(Theme.surfaceContainerHighest, 0.7))
                            border.width: isSelected ? 1 : 0
                            border.color: Utils.alpha(Theme.primary, 0.6)

                            Behavior on color { ColorAnimation { duration: 90 } }

                            Column {
                                anchors.centerIn: parent
                                spacing: 8

                                Text {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    text: modelData.glyph
                                    font.family: Config.iconFontFamily
                                    font.pixelSize: 25
                                    color: actionBtn.isSelected ? Theme.onPrimaryContainer : Theme.onSurface
                                }
                                Text {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    text: modelData.label
                                    font.family: Config.fontFamily
                                    font.pixelSize: 12
                                    font.weight: Font.Medium
                                    color: actionBtn.isSelected ? Theme.onPrimaryContainer : Utils.alpha(Theme.onSurfaceVariant, 0.95)
                                }
                            }

                            MouseArea {
                                id: actionMouse
                                anchors.fill: parent
                                hoverEnabled: true
                                onClicked: root.activate(index)
                                onEntered: root.selected = index
                            }
                        }
                    }
                }

                Text {
                    text: "← → navegar   ↵ confirmar   esc fechar"
                    font.family: Config.fontFamily
                    font.pixelSize: 11
                    color: Utils.alpha(Theme.onSurfaceVariant, 0.6)
                    leftPadding: 4
                }
            }
        }
    }
}
