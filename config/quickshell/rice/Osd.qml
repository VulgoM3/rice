import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import Quickshell.Services.Pipewire
import "Theme.js" as Theme
import "Config.js" as Config
import "Utils.js" as Utils

// OSD de volume (canto inferior central), exibido ao alterar o volume/mudo.
PanelWindow {
    id: root

    property bool shown: false
    property bool armed: false

    visible: shown
    color: "transparent"
    anchors {
        bottom: true
        left: true
        right: true
    }
    margins { bottom: 64 }
    implicitHeight: Config.osdHeight + 16
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "rice-osd"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    focusable: false

    IpcHandler {
        target: "osd"
        function showVolume(): void { root.show() }
    }

    PwObjectTracker {
        objects: [Pipewire.defaultAudioSink]
    }

    readonly property var sinkAudio: Pipewire.defaultAudioSink ? Pipewire.defaultAudioSink.audio : null
    readonly property bool muted: sinkAudio ? sinkAudio.muted : false
    readonly property real volume: sinkAudio ? sinkAudio.volume : 0
    readonly property string glyph: muted ? "󰖁" : (volume < 0.34 ? "󰕿" : (volume < 0.67 ? "󰖀" : "󰕾"))

    Connections {
        target: root.sinkAudio
        function onVolumeChanged() { if (root.armed) root.show(); }
        function onMutedChanged() { if (root.armed) root.show(); }
    }

    function show() {
        shown = true;
        box.opacity = 0;
        showAnim.restart();
        hideTimer.restart();
    }

    NumberAnimation {
        id: showAnim
        target: box
        property: "opacity"
        to: 1
        duration: 140
        easing.type: Easing.OutCubic
    }

    Timer {
        id: hideTimer
        interval: Config.osdTimeout
        repeat: false
        onTriggered: root.shown = false
    }
    // evita exibir o OSD só porque o sink apareceu no boot
    Timer {
        interval: 1500
        running: true
        repeat: false
        onTriggered: root.armed = true
    }

    Rectangle {
        id: box
        anchors.centerIn: parent
        opacity: 0
        width: Config.osdWidth
        height: Config.osdHeight
        radius: Config.osdHeight / 2
        color: Utils.alpha(Theme.surfaceContainerHigh, 0.97)
        border.width: 1
        border.color: Utils.alpha(Theme.outlineVariant, 0.6)

        Row {
            anchors.fill: parent
            anchors.leftMargin: 16
            anchors.rightMargin: 18
            spacing: 12

            Text {
                anchors.verticalCenter: parent.verticalCenter
                text: root.glyph
                font.family: Config.iconFontFamily
                font.pixelSize: 19
                color: root.muted ? Utils.alpha(Theme.onSurfaceVariant, 0.8) : Theme.primary
            }

            Column {
                anchors.verticalCenter: parent.verticalCenter
                width: parent.width - 50
                spacing: 6

                Row {
                    width: parent.width
                    Text {
                        text: root.muted ? "Mudo" : "Volume"
                        font.family: Config.fontFamily
                        font.pixelSize: 12
                        font.weight: Font.Medium
                        color: Theme.onSurface
                    }
                    Item { width: parent.width - 110; height: 1 }
                    Text {
                        text: Math.round(root.volume * 100) + "%"
                        font.family: Config.fontFamily
                        font.pixelSize: 12
                        font.weight: Font.DemiBold
                        color: Utils.alpha(Theme.primary, root.muted ? 0.6 : 1)
                    }
                }

                Rectangle {
                    width: parent.width
                    height: 6
                    radius: 3
                    color: Utils.alpha(Theme.surfaceContainerHighest, 0.95)

                    Rectangle {
                        width: Math.round(parent.width * (root.muted ? 0 : Utils.clamp(root.volume, 0, 1)))
                        height: parent.height
                        radius: 3
                        color: root.muted ? Utils.alpha(Theme.onSurfaceVariant, 0.6) : Theme.primary
                        Behavior on width { NumberAnimation { duration: 100; easing.type: Easing.OutCubic } }
                    }
                }
            }
        }
    }
}
