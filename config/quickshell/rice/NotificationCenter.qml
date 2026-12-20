import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import Quickshell.Services.Notifications
import "Theme.js" as Theme
import "Config.js" as Config
import "Utils.js" as Utils

// Central de notificações: histórico, "não perturbar" e limpar tudo.
PanelWindow {
    id: root

    property var manager
    property bool opened: false
    property real reveal: 0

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
    WlrLayershell.namespace: "rice-notification-center"
    WlrLayershell.keyboardFocus: opened ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
    focusable: opened

    function toggle() { if (opened) close(); else open(); }
    function open() {
        if (opened) return;
        opened = true;
        reveal = 0;
        openAnim.restart();
        if (manager) manager.markRead();
        focusTimer.restart();
    }
    function close() {
        if (!opened) return;
        opened = false;
        keyCatcher.focus = false;
    }

    function resolveIcon(entry) {
        var n = entry && entry.notif ? entry.notif : entry;
        var name = (entry && entry.appIcon) || (n && n.appIcon) || "";
        if (!name) {
            var dent = (entry && entry.desktopEntry) || (n && n.desktopEntry) || "";
            if (dent) {
                var de = DesktopEntries.byId(dent);
                if (de) name = de.icon || "";
            }
        }
        if (!name) return Quickshell.iconPath("dialog-information");
        if (name.charAt(0) === "/") return "file://" + name;
        if (Quickshell.hasThemeIcon(name)) return Quickshell.iconPath(name);
        return Quickshell.iconPath("dialog-information");
    }

    IpcHandler {
        target: "notification-center"
        function toggle(): void { root.toggle(); }
        function open(): void { root.open(); }
        function close(): void { root.close(); }
    }

    onOpenedChanged: {
        if (opened) {
            if (manager) manager.markRead();
        }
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
        color: Utils.alpha(Theme.scrim, 0.25 * root.reveal)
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
            }
        }

        Rectangle {
            id: card
            anchors.top: parent.top
            anchors.right: parent.right
            anchors.topMargin: Config.barHeight + Config.barMargin + 8
            anchors.rightMargin: Config.barMargin
            width: 390
            height: cardCol.implicitHeight + 28
            radius: 18
            color: Utils.alpha(Theme.surfaceContainerHigh, 0.90)
            border.width: 1
            border.color: Utils.alpha(Theme.primary, 0.35)
            opacity: root.reveal
            scale: 0.98 + 0.02 * root.reveal

            MouseArea {
                anchors.fill: parent
                acceptedButtons: Qt.AllButtons
            }

            Column {
                id: cardCol
                x: 14
                y: 14
                width: parent.width - 28
                spacing: 10

                Row {
                    width: parent.width
                    spacing: 6

                    Text {
                        anchors.verticalCenter: parent.verticalCenter
                        text: "Notificações"
                        font.family: Config.fontFamily
                        font.pixelSize: 15
                        font.weight: Font.DemiBold
                        color: Theme.onSurface
                        width: parent.width - dndBtn.width - clearBtn.width - 12
                    }

                    Rectangle {
                        id: dndBtn
                        width: dndRow.implicitWidth + 16
                        height: 28
                        radius: 9
                        color: (root.manager && root.manager.dnd)
                            ? Utils.alpha(Theme.primaryContainer, 0.92)
                            : (dndMouse.containsMouse ? Utils.alpha(Theme.primary, 0.14) : "transparent")

                        Row {
                            id: dndRow
                            anchors.centerIn: parent
                            spacing: 5
                            Text {
                                text: (root.manager && root.manager.dnd) ? "󰂛" : "󰂚"
                                font.family: Config.iconFontFamily
                                font.pixelSize: 14
                                color: (root.manager && root.manager.dnd) ? Theme.onPrimaryContainer : Theme.onSurface
                                height: 20
                                verticalAlignment: Text.AlignVCenter
                            }
                        }
                        MouseArea {
                            id: dndMouse
                            anchors.fill: parent
                            hoverEnabled: true
                            onClicked: { if (root.manager) root.manager.dnd = !root.manager.dnd; }
                        }
                    }

                    Rectangle {
                        id: clearBtn
                        width: clearRow.implicitWidth + 16
                        height: 28
                        radius: 9
                        color: clearMouse.containsMouse ? Utils.alpha(Theme.error, 0.16) : "transparent"
                        opacity: root.manager && root.manager.history.length > 0 ? 1 : 0.4

                        Row {
                            id: clearRow
                            anchors.centerIn: parent
                            spacing: 5
                            Text {
                                text: "󰃢"
                                font.family: Config.iconFontFamily
                                font.pixelSize: 13
                                color: Theme.error
                                height: 20
                                verticalAlignment: Text.AlignVCenter
                            }
                        }
                        MouseArea {
                            id: clearMouse
                            anchors.fill: parent
                            hoverEnabled: true
                            enabled: root.manager && root.manager.history.length > 0
                            onClicked: { if (root.manager) root.manager.clearHistory(); }
                        }
                    }
                }

                Rectangle {
                    width: parent.width
                    height: 1
                    color: Utils.alpha(Theme.outlineVariant, 0.5)
                }

                ListView {
                    id: histList
                    width: parent.width
                    height: Math.min((root.manager ? root.manager.history.length : 0), 6) * 76
                    visible: root.manager && root.manager.history.length > 0
                    clip: true
                    spacing: 2
                    model: root.manager ? root.manager.history : []
                    boundsBehavior: Flickable.StopAtBounds

                    delegate: Rectangle {
                        id: histRow
                        required property var modelData
                        readonly property var entry: modelData
                        readonly property var n: entry && entry.notif ? entry.notif : entry
                        // usa a cópia salva no histórico; o Notification original pode ter sido invalidado
                        readonly property string appName: (entry && entry.appName !== undefined) ? entry.appName : (n && n.appName ? n.appName : "")
                        readonly property string summary: (entry && entry.summary !== undefined) ? entry.summary : (n && n.summary ? n.summary : "")
                        readonly property string body: (entry && entry.body !== undefined) ? entry.body : (n && n.body ? n.body : "")
                        readonly property bool urgent: (entry && entry.urgency !== undefined) ? entry.urgency === NotificationUrgency.Critical : (!!n && n.urgency === NotificationUrgency.Critical)

                        width: histList.width
                        height: 74
                        radius: 11
                        color: histMouse.containsMouse ? Utils.alpha(Theme.primary, 0.09) : "transparent"

                        Row {
                            anchors.fill: parent
                            anchors.leftMargin: 8
                            anchors.rightMargin: 4
                            spacing: 10

                            Image {
                                anchors.verticalCenter: parent.verticalCenter
                                width: 20
                                height: 20
                                sourceSize.width: 32
                                sourceSize.height: 32
                                smooth: true
                                source: root.resolveIcon(histRow.entry)
                            }

                            Column {
                                anchors.verticalCenter: parent.verticalCenter
                                width: parent.width - 20 - 10 - 26
                                spacing: 2

                                Text {
                                    width: parent.width
                                    text: (histRow.appName ? histRow.appName + "  ·  " : "") + histRow.summary
                                    elide: Text.ElideRight
                                    font.family: Config.fontFamily
                                    font.pixelSize: 13
                                    font.weight: Font.DemiBold
                                    color: histRow.urgent ? Theme.error : Theme.onSurface
                                }
                                Text {
                                    visible: text !== ""
                                    width: parent.width
                                    text: histRow.body.replace(/<[^>]*>/g, "")
                                    elide: Text.ElideRight
                                    maximumLineCount: 2
                                    wrapMode: Text.Wrap
                                    font.family: Config.fontFamily
                                    font.pixelSize: 12
                                    lineHeight: 1.1
                                    color: Utils.alpha(Theme.onSurfaceVariant, 0.9)
                                }
                            }

                            Rectangle {
                                width: 24
                                height: 24
                                radius: 8
                                anchors.verticalCenter: parent.verticalCenter
                                color: histCloseMouse.containsMouse ? Utils.alpha(Theme.onSurface, 0.12) : "transparent"

                                Text {
                                    anchors.centerIn: parent
                                    text: "󰅖"
                                    font.family: Config.iconFontFamily
                                    font.pixelSize: 12
                                    color: Utils.alpha(Theme.onSurfaceVariant, 0.9)
                                }
                                MouseArea {
                                    id: histCloseMouse
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    onClicked: { if (root.manager) root.manager.removeFromHistory(histRow.entry); }
                                }
                            }
                        }

                        MouseArea {
                            id: histMouse
                            anchors.fill: parent
                            hoverEnabled: true
                            acceptedButtons: Qt.NoButton
                            z: -1
                        }
                    }
                }

                Item {
                    width: parent.width
                    height: (root.manager && root.manager.history.length > 0) ? 0 : 70
                    visible: !root.manager || root.manager.history.length === 0

                    Text {
                        anchors.centerIn: parent
                        text: "Nenhuma notificação"
                        font.family: Config.fontFamily
                        font.pixelSize: 13
                        color: Utils.alpha(Theme.onSurfaceVariant, 0.8)
                    }
                }
            }
        }
    }
}
