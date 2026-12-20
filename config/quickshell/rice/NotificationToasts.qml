import QtQuick
import Quickshell
import Quickshell.Wayland
import Quickshell.Services.Notifications
import "Theme.js" as Theme
import "Config.js" as Config
import "Utils.js" as Utils

// Toasts de notificação no canto superior direito (abaixo da barra).
PanelWindow {
    id: root

    property var manager

    visible: manager !== null && manager.toasts.length > 0
    color: "transparent"
    anchors {
        top: true
        right: true
    }
    margins {
        top: Config.barHeight + Config.barMargin + 8
        right: Config.barMargin
    }
    implicitWidth: Config.notificationWidth
    implicitHeight: column.implicitHeight
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "rice-notification-toasts"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    focusable: false

    function resolveIcon(n) {
        var name = (n && n.appIcon) || "";
        if (!name && n && n.desktopEntry) {
            var de = DesktopEntries.byId(n.desktopEntry);
            if (de) name = de.icon || "";
        }
        if (!name) return Quickshell.iconPath("dialog-information");
        if (name.charAt(0) === "/") return "file://" + name;
        if (Quickshell.hasThemeIcon(name)) return Quickshell.iconPath(name);
        return Quickshell.iconPath("dialog-information");
    }

    Column {
        id: column
        width: parent.width
        spacing: 8

        Repeater {
            model: root.manager ? root.manager.toasts : []
            delegate: Rectangle {
                id: toast
                required property var modelData
                readonly property var n: modelData
                // guards: durante reload/limpeza o objeto Notification pode virar null
                readonly property string appName: n ? (n.appName || "") : ""
                readonly property string summary: n ? (n.summary || "") : ""
                readonly property string body: n ? (n.body || "") : ""
                readonly property var actions: (n && n.actions) ? n.actions : []
                readonly property bool urgent: !!n && n.urgency === NotificationUrgency.Critical

                width: Config.notificationWidth
                implicitHeight: toastCol.implicitHeight + 26
                radius: 14
                color: urgent
                    ? Utils.alpha(Theme.errorContainer, 0.93)
                    : Utils.alpha(Theme.surfaceContainerHigh, 0.90)
                border.width: 1
                border.color: urgent
                    ? Utils.alpha(Theme.error, 0.65)
                    : Utils.alpha(Theme.outlineVariant, 0.6)

                NumberAnimation on opacity {
                    from: 0
                    to: 1
                    duration: 140
                    easing.type: Easing.OutCubic
                }

                // Clique no corpo fecha o toast
                MouseArea {
                    anchors.fill: parent
                    onClicked: root.manager.dismissToast(toast.n)
                }

                Timer {
                    interval: Math.max(2000, (toast.n && toast.n.expireTimeout > 0) ? toast.n.expireTimeout : Config.notificationTimeout)
                    running: true
                    repeat: false
                    onTriggered: root.manager.expireToast(toast.n)
                }

                Column {
                    id: toastCol
                    x: 14
                    y: 13
                    width: parent.width - 28
                    spacing: 7

                    Row {
                        width: parent.width
                        spacing: 10

                        Image {
                            width: 24
                            height: 24
                            sourceSize.width: 32
                            sourceSize.height: 32
                            smooth: true
                            source: root.resolveIcon(toast.n)
                        }

                        Column {
                            width: parent.width - 24 - 10 - 26
                            spacing: 1

                            Text {
                                width: parent.width
                                text: toast.appName || "Notificação"
                                elide: Text.ElideRight
                                font.family: Config.fontFamily
                                font.pixelSize: 11
                                font.weight: Font.Medium
                                color: toast.urgent
                                    ? Utils.alpha(Theme.onErrorContainer, 0.8)
                                    : Utils.alpha(Theme.onSurfaceVariant, 0.85)
                            }
                            Text {
                                width: parent.width
                                text: toast.summary
                                elide: Text.ElideRight
                                maximumLineCount: 2
                                wrapMode: Text.Wrap
                                font.family: Config.fontFamily
                                font.pixelSize: 14
                                font.weight: Font.DemiBold
                                color: toast.urgent ? Theme.onErrorContainer : Theme.onSurface
                            }
                        }

                        // Fechar
                        Rectangle {
                            width: 24
                            height: 24
                            radius: 8
                            color: closeMouse.containsMouse ? Utils.alpha(Theme.onSurface, 0.12) : "transparent"

                            Text {
                                anchors.centerIn: parent
                                text: "󰅖"
                                font.family: Config.iconFontFamily
                                font.pixelSize: 13
                                color: toast.urgent
                                    ? Utils.alpha(Theme.onErrorContainer, 0.85)
                                    : Utils.alpha(Theme.onSurfaceVariant, 0.9)
                            }
                            MouseArea {
                                id: closeMouse
                                anchors.fill: parent
                                hoverEnabled: true
                                onClicked: root.manager.dismissToast(toast.n)
                            }
                        }
                    }

                    Text {
                        visible: text !== ""
                        width: parent.width
                        text: toast.body
                        textFormat: Text.StyledText
                        wrapMode: Text.Wrap
                        maximumLineCount: 5
                        elide: Text.ElideRight
                        font.family: Config.fontFamily
                        font.pixelSize: 13
                        lineHeight: 1.15
                        color: toast.urgent
                            ? Utils.alpha(Theme.onErrorContainer, 0.92)
                            : Utils.alpha(Theme.onSurfaceVariant, 0.95)
                    }

                    Row {
                        visible: toast.actions.length > 0
                        width: parent.width
                        spacing: 8

                        Repeater {
                            model: toast.actions.slice(0, 3)
                            delegate: Rectangle {
                                id: actionBtn
                                required property var modelData
                                width: actionText.implicitWidth + 22
                                height: 28
                                radius: 9
                                color: actionMouse.containsMouse
                                    ? Utils.alpha(Theme.primary, 0.3)
                                    : Utils.alpha(Theme.primaryContainer, 0.75)

                                Behavior on color { ColorAnimation { duration: 80 } }

                                Text {
                                    id: actionText
                                    anchors.centerIn: parent
                                    text: actionBtn.modelData.text
                                    font.family: Config.fontFamily
                                    font.pixelSize: 12
                                    font.weight: Font.Medium
                                    color: Theme.onPrimaryContainer
                                }
                                MouseArea {
                                    id: actionMouse
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    onClicked: {
                                        actionBtn.modelData.invoke();
                                        root.manager.dismissToast(toast.n);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
