import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Hyprland
import Quickshell.Wayland
import Quickshell.Services.Pipewire
import Quickshell.Services.Mpris
import Quickshell.Services.SystemTray
import "Theme.js" as Theme
import "Config.js" as Config
import "Utils.js" as Utils

// Barra superior (uma instância por monitor, criada via Variants em shell.qml).
PanelWindow {
    id: root

    property int unreadCount: 0

    signal launcherRequested()
    signal powerMenuRequested()
    signal notificationsRequested()
    signal dashboardRequested()

    // ----- estado -----
    property var hyprWs: []
    property var trayItems: []
    property string netState: "none"
    property int btPowered: 0
    property int btConnected: 0
    property int cpuUsage: 0
    property int memUsage: 0

    anchors {
        top: true
        left: true
        right: true
    }
    margins {
        top: Config.barMargin
        left: Config.barMargin
        right: Config.barMargin
    }
    implicitHeight: Config.barHeight
    color: "transparent"

    // o compositor soma a margem (barMargin) à zona exclusiva
    exclusiveZone: Config.barHeight
    exclusionMode: ExclusionMode.Normal
    WlrLayershell.layer: WlrLayer.Top
    WlrLayershell.namespace: "rice-bar"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
    focusable: false

    // ----- fontes de dados -----
    Connections {
        target: Hyprland.workspaces
        function onValuesChanged() { root.hyprWs = Hyprland.workspaces.values; }
    }
    Connections {
        target: SystemTray.items
        function onValuesChanged() { root.trayItems = SystemTray.items.values; }
    }

    PwObjectTracker {
        objects: [Pipewire.defaultAudioSink]
    }

    SystemClock {
        id: clock
        precision: SystemClock.Minutes
    }

    Process {
        id: sysPoll
        command: ["bash", "-c", Config.sysPollScript]
        stdout: SplitParser {
            onRead: (line) => root.handleSysLine(line)
        }
    }
    Process {
        id: statsPoll
        command: ["bash", "-c", Config.statsScript]
        stdout: SplitParser {
            onRead: (line) => root.handleStatsLine(line)
        }
    }

    Component.onCompleted: {
        root.hyprWs = Hyprland.workspaces.values;
        root.trayItems = SystemTray.items.values;
        sysPoll.running = true;
        statsPoll.running = true;
    }

    // ----- derived -----
    readonly property int focusedWorkspaceId: Hyprland.focusedWorkspace ? Hyprland.focusedWorkspace.id : 0
    // fallback: no boot o Hyprland.activeToplevel pode ficar nulo até o 1º evento
    readonly property var activeTop: {
        if (Hyprland.activeToplevel)
            return Hyprland.activeToplevel;
        var ts = Hyprland.toplevels ? Hyprland.toplevels.values : [];
        for (var i = 0; i < ts.length; i++) {
            if (ts[i] && ts[i].activated)
                return ts[i];
        }
        return null;
    }
    readonly property string activeTitle: activeTop ? (activeTop.title || "") : ""

    readonly property var sink: Pipewire.defaultAudioSink
    readonly property var sinkAudio: sink ? sink.audio : null
    readonly property bool muted: sinkAudio ? sinkAudio.muted : false
    readonly property real volume: sinkAudio ? sinkAudio.volume : 0
    readonly property string volumeGlyph: muted ? "󰖁" : (volume < 0.34 ? "󰕿" : (volume < 0.67 ? "󰖀" : "󰕾"))

    readonly property var mediaPlayer: {
        var ps = Mpris.players ? Mpris.players.values : [];
        for (var i = 0; i < ps.length; i++)
            if (ps[i].isPlaying && ps[i].trackTitle) return ps[i];
        for (var j = 0; j < ps.length; j++)
            if (ps[j].trackTitle) return ps[j];
        return null;
    }
    readonly property string mediaText: {
        var p = root.mediaPlayer;
        if (!p) return "";
        var t = p.trackTitle || "";
        if (p.trackArtist) t += "  ·  " + p.trackArtist;
        return t;
    }

    readonly property string netGlyph: netState === "eth" ? "󰈀" : (netState === "wifi" ? "󰤨" : "󰤭")
    readonly property string btGlyph: btPowered === 0 ? "󰂲" : (btConnected > 0 ? "󰂱" : "󰂯")

    function wsFor(id) {
        for (var i = 0; i < root.hyprWs.length; i++)
            if (root.hyprWs[i].id === id) return root.hyprWs[i];
        return null;
    }
    function wsOccupied(id) {
        var w = wsFor(id);
        return w !== null && w.windows > 0;
    }
    function wsUrgent(id) {
        var w = wsFor(id);
        return w !== null && w.urgent;
    }

    function handleSysLine(line) {
        if (line.indexOf("NET ") === 0) {
            root.netState = line.substring(4).trim();
        } else if (line.indexOf("BT ") === 0) {
            var p = line.substring(3).trim().split(" ");
            root.btPowered = p[0] === "yes" ? 1 : 0;
            root.btConnected = (p.length > 1 && p[1] === "1") ? 1 : 0;
        }
    }
    function handleStatsLine(line) {
        if (line.indexOf("STAT ") !== 0) return;
        var p = line.split(" ");
        if (p.length >= 3) {
            root.cpuUsage = parseInt(p[1]) || 0;
            root.memUsage = parseInt(p[2]) || 0;
        }
    }

    function adjustVolume(step) {
        var s = Pipewire.defaultAudioSink;
        if (!s || !s.audio) return;
        s.audio.volume = Utils.clamp(s.audio.volume + step, 0, 1);
        if (s.audio.muted && step > 0) s.audio.muted = false;
    }
    function toggleMute() {
        var s = Pipewire.defaultAudioSink;
        if (s && s.audio) s.audio.muted = !s.audio.muted;
    }

    function resolveIcon(name, fallback) {
        if (!name) return Quickshell.iconPath(fallback || "image-missing");
        if (name.charAt(0) === "/") return "file://" + name;
        if (Quickshell.hasThemeIcon(name)) return Quickshell.iconPath(name);
        return Quickshell.iconPath(fallback || "image-missing");
    }

    // ----- visual -----
    Rectangle {
        id: barBg
        anchors.fill: parent
        radius: Config.barRadius
        color: Utils.alpha(Theme.surfaceContainer, Config.barBackgroundOpacity)
        border.width: 1
        border.color: Utils.alpha(Theme.outlineVariant, 0.55)

        // brilho sutil na borda superior (efeito de vidro)
        Rectangle {
            anchors.top: parent.top
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.topMargin: 1
            anchors.leftMargin: 16
            anchors.rightMargin: 16
            height: 1
            radius: 1
            color: Utils.alpha(Theme.onSurface, 0.06)
        }

        // ================= ESQUERDA =================
        Row {
            id: leftRow
            anchors.left: parent.left
            anchors.leftMargin: 8
            anchors.verticalCenter: parent.verticalCenter
            spacing: Config.barSpacing

            BarButton {
                visible: Config.showLauncherButton
                glyph: "󰣇"
                iconSize: 16
                tooltip: "Launcher"
                onClicked: root.launcherRequested()
            }

            Row {
                visible: Config.showWorkspaces
                spacing: 2
                anchors.verticalCenter: parent.verticalCenter

                Repeater {
                    model: Config.workspaceCount
                    delegate: Rectangle {
                        id: wsBtn
                        property int wsId: index + 1
                        readonly property bool isFocused: root.focusedWorkspaceId === wsBtn.wsId
                        readonly property bool occupied: root.wsOccupied(wsBtn.wsId)
                        readonly property bool urgent: root.wsUrgent(wsBtn.wsId)

                        width: 28
                        height: 28
                        radius: 9
                        color: isFocused
                            ? Utils.alpha(Theme.primaryContainer, 0.95)
                            : (wsMouse.containsMouse
                                ? Utils.alpha(Theme.primary, 0.16)
                                : (occupied ? Utils.alpha(Theme.surfaceContainerHighest, 0.8) : "transparent"))
                        border.width: urgent ? 1 : 0
                        border.color: Theme.error

                        Behavior on color { ColorAnimation { duration: 90 } }

                        Text {
                            anchors.centerIn: parent
                            text: wsBtn.wsId
                            font.family: Config.fontFamily
                            font.pixelSize: 13
                            font.weight: wsBtn.isFocused ? Font.DemiBold : Font.Medium
                            color: wsBtn.isFocused
                                ? Theme.onPrimaryContainer
                                : (wsBtn.occupied ? Theme.onSurface : Utils.alpha(Theme.onSurfaceVariant, 0.6))
                        }
                        Rectangle {
                            visible: wsBtn.occupied && !wsBtn.isFocused
                            width: 4
                            height: 4
                            radius: 2
                            color: Utils.alpha(Theme.primary, 0.85)
                            anchors.horizontalCenter: parent.horizontalCenter
                            anchors.bottom: parent.bottom
                            anchors.bottomMargin: 2
                        }

                        MouseArea {
                            id: wsMouse
                            anchors.fill: parent
                            hoverEnabled: true
                            onClicked: Hyprland.dispatch("workspace " + wsBtn.wsId)
                        }
                    }
                }
            }

            Text {
                visible: Config.showActiveWindow && root.activeTitle !== ""
                anchors.verticalCenter: parent.verticalCenter
                width: Math.min(implicitWidth, 250)
                text: root.activeTitle
                elide: Text.ElideRight
                font.family: Config.fontFamily
                font.pixelSize: 12
                color: Utils.alpha(Theme.onSurfaceVariant, 0.9)
                leftPadding: 6
            }
        }

        // ================= CENTRO =================
        Row {
            id: centerRow
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.verticalCenter: parent.verticalCenter
            spacing: 12

            // Player de mídia (MPRIS)
            Rectangle {
                visible: Config.showMedia && root.mediaPlayer !== null
                height: 28
                width: mediaRow.implicitWidth + 10
                radius: 9
                color: Utils.alpha(Theme.surfaceContainerHighest, 0.72)
                anchors.verticalCenter: parent.verticalCenter

                Row {
                    id: mediaRow
                    anchors.centerIn: parent
                    spacing: 2

                    BarButton {
                        glyph: "󰒮"
                        iconSize: 13
                        buttonHeight: 24
                        horizontalPadding: 5
                        enabled: root.mediaPlayer !== null && root.mediaPlayer.canGoPrevious
                        onClicked: { if (root.mediaPlayer) root.mediaPlayer.previous(); }
                    }
                    BarButton {
                        glyph: root.mediaPlayer && root.mediaPlayer.isPlaying ? "󰏤" : "󰐊"
                        iconSize: 14
                        buttonHeight: 24
                        horizontalPadding: 5
                        enabled: root.mediaPlayer !== null && root.mediaPlayer.canControl
                        onClicked: { if (root.mediaPlayer) root.mediaPlayer.togglePlaying(); }
                    }
                    BarButton {
                        glyph: "󰒭"
                        iconSize: 13
                        buttonHeight: 24
                        horizontalPadding: 5
                        enabled: root.mediaPlayer !== null && root.mediaPlayer.canGoNext
                        onClicked: { if (root.mediaPlayer) root.mediaPlayer.next(); }
                    }
                    Text {
                        text: root.mediaText
                        width: Math.min(implicitWidth, 200)
                        elide: Text.ElideRight
                        height: 20
                        verticalAlignment: Text.AlignVCenter
                        font.family: Config.fontFamily
                        font.pixelSize: 12
                        font.weight: Font.Medium
                        color: Theme.onSurface
                        leftPadding: 4
                        rightPadding: 4
                    }
                }
            }

            // Relógio + data
            Rectangle {
                visible: Config.showClock
                height: 28
                width: clockRow.implicitWidth + 14
                radius: 9
                color: clockMouse.containsMouse ? Utils.alpha(Theme.primary, 0.12) : "transparent"
                anchors.verticalCenter: parent.verticalCenter

                Row {
                    id: clockRow
                    anchors.centerIn: parent
                    spacing: 8

                    Text {
                        text: Qt.formatTime(clock.date, "HH:mm")
                        font.family: Config.fontFamily
                        font.pixelSize: 14
                        font.weight: Font.DemiBold
                        color: Theme.primary
                        height: 20
                        verticalAlignment: Text.AlignVCenter
                    }
                    Text {
                        text: clock.date.toLocaleDateString(Qt.locale(), "ddd, d MMM")
                        font.family: Config.fontFamily
                        font.pixelSize: 12
                        color: Utils.alpha(Theme.onSurfaceVariant, 0.9)
                        height: 20
                        verticalAlignment: Text.AlignVCenter
                    }
                }
                MouseArea {
                    id: clockMouse
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.dashboardRequested()
                }
            }
        }

        // ================= DIREITA =================
        Row {
            id: rightRow
            anchors.right: parent.right
            anchors.rightMargin: 8
            anchors.verticalCenter: parent.verticalCenter
            spacing: 2

            // Bandeja do sistema (StatusNotifier)
            Row {
                visible: Config.showTray && root.trayItems.length > 0
                spacing: 2
                anchors.verticalCenter: parent.verticalCenter

                Repeater {
                    model: root.trayItems
                    delegate: Item {
                        width: 24
                        height: 28

                        Image {
                            anchors.centerIn: parent
                            width: 16
                            height: 16
                            sourceSize.width: 32
                            sourceSize.height: 32
                            smooth: true
                            source: root.resolveIcon(modelData.icon, "image-missing")
                        }
                        MouseArea {
                            anchors.fill: parent
                            hoverEnabled: true
                            acceptedButtons: Qt.LeftButton | Qt.RightButton | Qt.MiddleButton
                            onClicked: (m) => {
                                if (!modelData) return;
                                if (m.button === Qt.LeftButton) {
                                    modelData.activate();
                                } else if (m.button === Qt.MiddleButton) {
                                    modelData.secondaryActivate();
                                } else if (modelData.hasMenu) {
                                    var p = mapToItem(root.contentItem, m.x, m.y);
                                    modelData.display(root, Math.round(p.x), Math.round(p.y));
                                }
                            }
                        }
                    }
                }
            }

            // Sino de notificações
            Item {
                visible: Config.showNotifications
                width: 32
                height: 28
                anchors.verticalCenter: parent.verticalCenter

                BarButton {
                    anchors.centerIn: parent
                    glyph: root.unreadCount > 0 ? "󰂚" : "󰂜"
                    iconSize: 15
                    onClicked: root.notificationsRequested()
                }
                Rectangle {
                    visible: root.unreadCount > 0
                    anchors.top: parent.top
                    anchors.right: parent.right
                    anchors.topMargin: 1
                    anchors.rightMargin: 0
                    height: 14
                    width: Math.max(14, badgeText.implicitWidth + 6)
                    radius: 7
                    color: Theme.error
                    Text {
                        id: badgeText
                        anchors.centerIn: parent
                        text: root.unreadCount > 99 ? "99+" : root.unreadCount
                        color: Theme.onError
                        font.family: Config.fontFamily
                        font.pixelSize: 9
                        font.weight: Font.Bold
                    }
                }
            }

            Rectangle {
                visible: Config.showNetwork || Config.showBluetooth
                width: 1; height: 16
                color: Utils.alpha(Theme.outlineVariant, 0.5)
                anchors.verticalCenter: parent.verticalCenter
            }

            BarButton {
                visible: Config.showNetwork
                glyph: root.netGlyph
                tooltip: "Rede"
                onClicked: Quickshell.execDetached(["nm-connection-editor"])
            }

            BarButton {
                visible: Config.showBluetooth
                glyph: root.btGlyph
                iconSize: 14
                tooltip: "Bluetooth"
                onClicked: Quickshell.execDetached(["blueman-manager"])
            }

            BarButton {
                visible: Config.showVolume
                glyph: root.volumeGlyph
                label: Math.round(root.volume * 100) + "%"
                labelSize: 12
                tooltip: "Volume"
                onClicked: root.toggleMute()
                onWheeled: (delta) => root.adjustVolume(delta > 0 ? Config.volumeStep : -Config.volumeStep)
            }

            // CPU / RAM
            Rectangle {
                visible: Config.showSystemStats
                height: 28
                width: statsRow.implicitWidth + 14
                radius: 9
                color: statsMouse.containsMouse ? Utils.alpha(Theme.primary, 0.12) : "transparent"
                anchors.verticalCenter: parent.verticalCenter

                Row {
                    id: statsRow
                    anchors.centerIn: parent
                    spacing: 4

                    Text {
                        text: "󰻠"
                        font.family: Config.iconFontFamily
                        font.pixelSize: 13
                        color: Utils.alpha(Theme.onSurfaceVariant, 0.9)
                        height: 20
                        verticalAlignment: Text.AlignVCenter
                    }
                    Text {
                        text: root.cpuUsage + "%"
                        font.family: Config.fontFamily
                        font.pixelSize: 12
                        color: Theme.onSurfaceVariant
                        height: 20
                        verticalAlignment: Text.AlignVCenter
                    }
                    Item { width: 3; height: 1 }
                    Text {
                        text: "󰍛"
                        font.family: Config.iconFontFamily
                        font.pixelSize: 13
                        color: Utils.alpha(Theme.onSurfaceVariant, 0.9)
                        height: 20
                        verticalAlignment: Text.AlignVCenter
                    }
                    Text {
                        text: root.memUsage + "%"
                        font.family: Config.fontFamily
                        font.pixelSize: 12
                        color: Theme.onSurfaceVariant
                        height: 20
                        verticalAlignment: Text.AlignVCenter
                    }
                }
                MouseArea {
                    id: statsMouse
                    anchors.fill: parent
                    hoverEnabled: true
                    onClicked: Quickshell.execDetached(["kitty", "-e", "btop"])
                }
            }

            Rectangle {
                visible: Config.showPowerButton
                width: 1; height: 16
                color: Utils.alpha(Theme.outlineVariant, 0.5)
                anchors.verticalCenter: parent.verticalCenter
            }

            BarButton {
                visible: Config.showPowerButton
                glyph: "󰐥"
                iconSize: 15
                tooltip: "Energia"
                danger: false
                onClicked: root.powerMenuRequested()
            }
        }
    }
}
