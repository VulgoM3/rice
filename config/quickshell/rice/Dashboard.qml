import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import Quickshell.Services.Mpris
import Quickshell.Widgets
import "Theme.js" as Theme
import "Config.js" as Config
import "Utils.js" as Utils

// Painel do relógio: mídia em reprodução (MPRIS, com seek) + sistema (CPU, RAM, GPU).
// Aberto pelo relógio da barra (Quickshell ou Waybar) via `rice/dashboard` (IPC "dashboard").
PanelWindow {
    id: root

    property bool opened: false
    property real reveal: 0

    // ----- mídia (MPRIS) -----
    readonly property var player: {
        var ps = Mpris.players ? Mpris.players.values : [];
        for (var i = 0; i < ps.length; i++)
            if (ps[i] && ps[i].isPlaying && ps[i].trackTitle) return ps[i];
        for (var j = 0; j < ps.length; j++)
            if (ps[j] && ps[j].trackTitle) return ps[j];
        for (var k = 0; k < ps.length; k++)
            if (ps[k]) return ps[k];
        return null;
    }
    readonly property bool hasTrack: root.player !== null && !!(root.player.trackTitle || root.player.trackArtist)
    readonly property bool playing: root.player !== null && root.player.isPlaying
    readonly property string trackTitle: root.player && root.player.trackTitle ? root.player.trackTitle : "Nenhuma mídia tocando"
    readonly property string trackArtist: {
        if (!root.player) return "Abra um player (Firefox, Spotify, mpv…)";
        if (root.player.trackArtist) return root.player.trackArtist;
        if (root.player.trackAlbumArtist) return root.player.trackAlbumArtist;
        if (root.player.trackTitle) return "Artista desconhecido";
        return "Nada em reprodução";
    }
    readonly property string trackAlbum: root.player && root.player.trackAlbum ? root.player.trackAlbum : ""
    readonly property string artUrl: root.player && root.player.trackArtUrl ? root.player.trackArtUrl : ""
    readonly property string identity: root.player && root.player.identity ? root.player.identity : ""
    readonly property real trackLen: root.player && root.player.length > 0 ? root.player.length : 0

    property int posTick: 0
    property bool dragging: false
    property real dragPos: 0
    readonly property real livePos: {
        root.posTick;
        if (!root.player) return 0;
        var p = root.player.position || 0;
        if (!(p >= 0)) p = 0;
        return root.trackLen > 0 ? Math.min(p, root.trackLen) : p;
    }
    readonly property real shownPos: root.dragging ? root.dragPos : root.livePos
    readonly property real progress: root.trackLen > 0 ? Utils.clamp(root.shownPos / root.trackLen, 0, 1) : 0
    readonly property bool seekable: root.player !== null && root.player.canSeek && root.player.positionSupported && root.trackLen > 0

    // ----- sistema (CPU/RAM/GPU) -----
    property int cpu: 0
    property int mem: 0
    property real memUsedKb: 0
    property real memTotalKb: 0
    property bool gpuPresent: false
    property int gpu: 0
    property real vramUsed: 0
    property real vramTotal: 0
    property int gpuTemp: -1
    property string gpuName: "GPU"

    function toggle() { if (opened) close(); else open(); }
    function open() {
        if (opened) return;
        opened = true;
        reveal = 0;
        dragging = false;
        posTick++;
        openAnim.restart();
        focusTimer.restart();
    }
    function close() {
        if (!opened) return;
        opened = false;
        dragging = false;
        keyCatcher.focus = false;
    }

    function fmtTime(sec) {
        sec = Math.max(0, Math.floor(sec || 0));
        var h = Math.floor(sec / 3600);
        var m = Math.floor((sec % 3600) / 60);
        var s = sec % 60;
        if (h > 0)
            return h + ":" + (m < 10 ? "0" : "") + m + ":" + (s < 10 ? "0" : "") + s;
        return m + ":" + (s < 10 ? "0" : "") + s;
    }
    function fmtGiB(kb) { return (kb / 1048576).toFixed(1); }
    readonly property string memDetail: root.memTotalKb > 0
        ? fmtGiB(root.memUsedKb) + " / " + fmtGiB(root.memTotalKb) + " GiB"
        : ""
    readonly property string gpuDetail: {
        if (!root.gpuPresent) return "indisponível neste sistema";
        var parts = [root.gpuName];
        if (root.gpuTemp >= 0) parts.push(root.gpuTemp + " °C");
        if (root.vramTotal > 0)
            parts.push("VRAM " + (root.vramUsed / 1073741824).toFixed(1) + "/" + (root.vramTotal / 1073741824).toFixed(1) + " GiB");
        return parts.join(" · ");
    }

    function handleStats(line) {
        var p = ("" + line).trim().split(/\s+/);
        if (p[0] === "STAT" && p.length >= 5) {
            root.cpu = Utils.clamp(parseInt(p[1]) || 0, 0, 100);
            root.mem = Utils.clamp(parseInt(p[2]) || 0, 0, 100);
            root.memUsedKb = parseFloat(p[3]) || 0;
            root.memTotalKb = parseFloat(p[4]) || 0;
        } else if (p[0] === "GPU" && p.length >= 7) {
            root.gpuPresent = (parseInt(p[1]) || 0) > 0;
            root.gpu = Utils.clamp(parseInt(p[2]) || 0, 0, 100);
            root.vramUsed = parseFloat(p[3]) || 0;
            root.vramTotal = parseFloat(p[4]) || 0;
            root.gpuTemp = parseInt(p[5]);
            root.gpuName = p[6] || "GPU";
        }
    }

    IpcHandler {
        target: "dashboard"
        function toggle(): void { root.toggle(); }
        function open(): void { root.open(); }
        function close(): void { root.close(); }
    }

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
    WlrLayershell.namespace: "rice-dashboard"
    WlrLayershell.keyboardFocus: opened ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
    focusable: opened

    // Avança a posição da mídia enquanto toca (o MPRIS não emite PositionChanged).
    Timer {
        interval: 500
        repeat: true
        running: root.opened && root.playing
        onTriggered: root.posTick++
    }

    // Estatísticas de sistema (CPU/RAM/GPU) a cada ~2 s, só enquanto o painel está aberto.
    Process {
        id: statsPoll
        running: root.opened
        command: ["bash", "-c", Config.statsScript]
        stdout: SplitParser {
            onRead: (line) => root.handleStats(line)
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
        color: Utils.alpha(Theme.scrim, 0.22 * root.reveal)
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
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.topMargin: Config.barHeight + Config.barMargin + 8
            width: Config.dashboardWidth
            height: cardCol.implicitHeight + 32
            radius: 18
            color: Utils.alpha(Theme.surfaceContainerHigh, 0.92)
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
                x: 16
                y: 16
                width: parent.width - 32
                spacing: 11

                // ----- Cabeçalho da mídia -----
                RowLayout {
                    width: parent.width
                    spacing: 6

                    Text {
                        text: "󰝚"
                        font.family: Config.iconFontFamily
                        font.pixelSize: 15
                        color: Theme.primary
                        Layout.alignment: Qt.AlignVCenter
                    }
                    Text {
                        text: "Mídia"
                        font.family: Config.fontFamily
                        font.pixelSize: 14
                        font.weight: Font.DemiBold
                        color: Theme.onSurface
                        Layout.alignment: Qt.AlignVCenter
                    }
                    Rectangle {
                        visible: root.player !== null
                        Layout.alignment: Qt.AlignVCenter
                        width: statusTxt.implicitWidth + 14
                        height: 20
                        radius: 10
                        color: root.playing
                            ? Utils.alpha(Theme.primary, 0.16)
                            : Utils.alpha(Theme.surfaceContainerHighest, 0.9)
                        Text {
                            id: statusTxt
                            anchors.centerIn: parent
                            text: root.playing ? "Tocando" : "Pausado"
                            font.family: Config.fontFamily
                            font.pixelSize: 11
                            font.weight: Font.Medium
                            color: root.playing ? Theme.primary : Theme.onSurfaceVariant
                        }
                    }
                    Item { Layout.fillWidth: true }
                    Text {
                        visible: root.identity !== ""
                        text: root.identity
                        font.family: Config.fontFamily
                        font.pixelSize: 11
                        color: Utils.alpha(Theme.onSurfaceVariant, 0.8)
                        elide: Text.ElideRight
                        Layout.maximumWidth: 150
                        Layout.alignment: Qt.AlignVCenter
                    }
                }

                // ----- Capa + título/artista/álbum -----
                RowLayout {
                    width: parent.width
                    spacing: 14

                    ClippingRectangle {
                        Layout.preferredWidth: 88
                        Layout.preferredHeight: 88
                        radius: 14
                        color: Utils.alpha(Theme.surfaceContainerHighest, 0.9)

                        Rectangle {
                            anchors.fill: parent
                            radius: 14
                            gradient: Gradient {
                                GradientStop { position: 0.0; color: Utils.alpha(Theme.primaryContainer, 0.95) }
                                GradientStop { position: 1.0; color: Utils.alpha(Theme.secondaryContainer, 0.95) }
                            }
                            Text {
                                anchors.centerIn: parent
                                text: root.hasTrack ? "󰝚" : "󰝛"
                                font.family: Config.iconFontFamily
                                font.pixelSize: 34
                                color: Utils.alpha(Theme.onPrimaryContainer, 0.9)
                            }
                        }
                        Image {
                            anchors.fill: parent
                            source: root.artUrl
                            sourceSize.width: 176
                            sourceSize.height: 176
                            fillMode: Image.PreserveAspectCrop
                            asynchronous: true
                            cache: true
                            visible: status === Image.Ready
                        }
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        Layout.alignment: Qt.AlignVCenter
                        spacing: 3

                        Text {
                            Layout.fillWidth: true
                            text: root.trackTitle
                            elide: Text.ElideRight
                            maximumLineCount: 1
                            font.family: Config.fontFamily
                            font.pixelSize: 16
                            font.weight: Font.DemiBold
                            color: root.hasTrack ? Theme.onSurface : Utils.alpha(Theme.onSurfaceVariant, 0.9)
                        }
                        Text {
                            Layout.fillWidth: true
                            text: root.trackArtist
                            elide: Text.ElideRight
                            maximumLineCount: 1
                            font.family: Config.fontFamily
                            font.pixelSize: 13
                            color: root.hasTrack ? Utils.alpha(Theme.primary, 0.95) : Utils.alpha(Theme.onSurfaceVariant, 0.85)
                        }
                        Text {
                            Layout.fillWidth: true
                            visible: root.trackAlbum !== ""
                            text: root.trackAlbum
                            elide: Text.ElideRight
                            maximumLineCount: 1
                            font.family: Config.fontFamily
                            font.pixelSize: 11
                            color: Utils.alpha(Theme.onSurfaceVariant, 0.8)
                        }
                    }
                }

                // ----- Barra de progresso / seek -----
                ColumnLayout {
                    width: parent.width
                    spacing: 2

                    Item {
                        id: seekBar
                        Layout.fillWidth: true
                        Layout.preferredHeight: 20

                        Rectangle {
                            anchors.verticalCenter: parent.verticalCenter
                            width: parent.width
                            height: 6
                            radius: 3
                            color: Utils.alpha(Theme.surfaceContainerHighest, 0.95)
                        }
                        Rectangle {
                            anchors.verticalCenter: parent.verticalCenter
                            width: seekBar.width * root.progress
                            height: 6
                            radius: 3
                            color: root.seekable ? Theme.primary : Utils.alpha(Theme.primary, 0.55)
                        }
                        Rectangle {
                            visible: root.trackLen > 0
                            anchors.verticalCenter: parent.verticalCenter
                            width: 11
                            height: 11
                            radius: 6
                            x: Utils.clamp(seekBar.width * root.progress - width / 2, 0, Math.max(0, seekBar.width - width))
                            color: Theme.primary
                            border.width: 2
                            border.color: Utils.alpha(Theme.surfaceContainerHigh, 0.95)
                            scale: (root.dragging || seekMouse.containsMouse) ? 1.15 : 0.9
                            Behavior on scale { NumberAnimation { duration: 90 } }
                        }
                        MouseArea {
                            id: seekMouse
                            anchors.fill: parent
                            enabled: root.seekable
                            hoverEnabled: true
                            cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor

                            function posAt(mx) {
                                var w = width > 0 ? width : 1;
                                return Utils.clamp(mx / w, 0, 1) * root.trackLen;
                            }
                            onPressed: (m) => {
                                root.dragging = true;
                                root.dragPos = posAt(m.x);
                            }
                            onPositionChanged: (m) => {
                                if (root.dragging) root.dragPos = posAt(m.x);
                            }
                            onReleased: (m) => {
                                if (!root.dragging) return;
                                root.dragPos = posAt(m.x);
                                root.dragging = false;
                                if (root.player && root.seekable) {
                                    root.player.position = root.dragPos;
                                    root.posTick++;
                                }
                            }
                            onCanceled: root.dragging = false
                        }
                    }

                    Item {
                        Layout.fillWidth: true
                        Layout.preferredHeight: 14

                        Text {
                            anchors.left: parent.left
                            anchors.verticalCenter: parent.verticalCenter
                            text: root.fmtTime(root.shownPos)
                            font.family: Config.fontFamily
                            font.pixelSize: 11
                            color: Utils.alpha(Theme.onSurfaceVariant, 0.9)
                        }
                        Text {
                            anchors.right: parent.right
                            anchors.verticalCenter: parent.verticalCenter
                            text: root.fmtTime(root.trackLen)
                            font.family: Config.fontFamily
                            font.pixelSize: 11
                            color: Utils.alpha(Theme.onSurfaceVariant, 0.9)
                        }
                    }
                }

                // ----- Controles: anterior / play-pause / próximo -----
                Item {
                    width: parent.width
                    height: 44

                    Row {
                        anchors.centerIn: parent
                        spacing: 8

                        Rectangle {
                            id: prevBtn
                            width: 44
                            height: 44
                            radius: 22
                            readonly property bool usable: root.player !== null && root.player.canGoPrevious
                            opacity: usable ? 1 : 0.35
                            color: prevMouse.containsMouse && usable ? Utils.alpha(Theme.primary, 0.16) : "transparent"
                            Behavior on color { ColorAnimation { duration: 90 } }
                            Text {
                                anchors.centerIn: parent
                                text: "󰒮"
                                font.family: Config.iconFontFamily
                                font.pixelSize: 18
                                color: prevMouse.containsMouse && prevBtn.usable ? Theme.primary : Theme.onSurface
                            }
                            MouseArea {
                                id: prevMouse
                                anchors.fill: parent
                                hoverEnabled: true
                                enabled: prevBtn.usable
                                cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
                                onClicked: { if (root.player) root.player.previous(); }
                            }
                        }

                        Rectangle {
                            id: playBtn
                            width: 44
                            height: 44
                            radius: 22
                            readonly property bool usable: root.player !== null && root.player.canControl
                            opacity: usable ? 1 : 0.5
                            color: usable
                                ? (playMouse.containsMouse ? Theme.primary : Theme.primaryContainer)
                                : Theme.surfaceContainerHighest
                            Behavior on color { ColorAnimation { duration: 90 } }
                            Text {
                                anchors.centerIn: parent
                                text: root.playing ? "󰏤" : "󰐊"
                                font.family: Config.iconFontFamily
                                font.pixelSize: 21
                                color: playBtn.usable
                                    ? (playMouse.containsMouse ? Theme.onPrimary : Theme.onPrimaryContainer)
                                    : Utils.alpha(Theme.onSurfaceVariant, 0.7)
                            }
                            MouseArea {
                                id: playMouse
                                anchors.fill: parent
                                hoverEnabled: true
                                enabled: playBtn.usable
                                cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
                                onClicked: {
                                    if (root.player) root.player.togglePlaying();
                                    root.posTick++;
                                }
                            }
                        }

                        Rectangle {
                            id: nextBtn
                            width: 44
                            height: 44
                            radius: 22
                            readonly property bool usable: root.player !== null && root.player.canGoNext
                            opacity: usable ? 1 : 0.35
                            color: nextMouse.containsMouse && usable ? Utils.alpha(Theme.primary, 0.16) : "transparent"
                            Behavior on color { ColorAnimation { duration: 90 } }
                            Text {
                                anchors.centerIn: parent
                                text: "󰒭"
                                font.family: Config.iconFontFamily
                                font.pixelSize: 18
                                color: nextMouse.containsMouse && nextBtn.usable ? Theme.primary : Theme.onSurface
                            }
                            MouseArea {
                                id: nextMouse
                                anchors.fill: parent
                                hoverEnabled: true
                                enabled: nextBtn.usable
                                cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
                                onClicked: { if (root.player) root.player.next(); }
                            }
                        }
                    }
                }

                Rectangle {
                    width: parent.width
                    height: 1
                    color: Utils.alpha(Theme.outlineVariant, 0.5)
                }

                // ----- Cabeçalho do sistema -----
                RowLayout {
                    width: parent.width
                    spacing: 6

                    Text {
                        text: "󰒓"
                        font.family: Config.iconFontFamily
                        font.pixelSize: 15
                        color: Theme.primary
                        Layout.alignment: Qt.AlignVCenter
                    }
                    Text {
                        text: "Sistema"
                        font.family: Config.fontFamily
                        font.pixelSize: 14
                        font.weight: Font.DemiBold
                        color: Theme.onSurface
                        Layout.alignment: Qt.AlignVCenter
                    }
                    Item { Layout.fillWidth: true }
                    Text {
                        text: "atualiza a cada 2 s"
                        font.family: Config.fontFamily
                        font.pixelSize: 11
                        color: Utils.alpha(Theme.onSurfaceVariant, 0.7)
                        Layout.alignment: Qt.AlignVCenter
                    }
                }

                // ----- CPU -----
                Column {
                    width: parent.width
                    spacing: 5

                    RowLayout {
                        width: parent.width
                        spacing: 9

                        Rectangle {
                            Layout.preferredWidth: 26
                            Layout.preferredHeight: 26
                            radius: 8
                            color: Utils.alpha(Theme.primary, 0.16)
                            Text {
                                anchors.centerIn: parent
                                text: "󰻠"
                                font.family: Config.iconFontFamily
                                font.pixelSize: 14
                                color: Theme.primary
                            }
                        }
                        Text {
                            text: "CPU"
                            font.family: Config.fontFamily
                            font.pixelSize: 13
                            font.weight: Font.Medium
                            color: Theme.onSurface
                            Layout.alignment: Qt.AlignVCenter
                        }
                        Item { Layout.fillWidth: true }
                        Text {
                            text: root.cpu + "%"
                            font.family: Config.fontFamily
                            font.pixelSize: 13
                            font.weight: Font.DemiBold
                            color: Theme.onSurface
                            Layout.alignment: Qt.AlignVCenter
                        }
                    }
                    Rectangle {
                        width: parent.width
                        height: 6
                        radius: 3
                        color: Utils.alpha(Theme.surfaceContainerHighest, 0.9)
                        Rectangle {
                            width: parent.width * Utils.clamp(root.cpu / 100, 0, 1)
                            height: parent.height
                            radius: 3
                            color: Theme.primary
                            Behavior on width { NumberAnimation { duration: 280; easing.type: Easing.OutCubic } }
                        }
                    }
                }

                // ----- RAM -----
                Column {
                    width: parent.width
                    spacing: 5

                    RowLayout {
                        width: parent.width
                        spacing: 9

                        Rectangle {
                            Layout.preferredWidth: 26
                            Layout.preferredHeight: 26
                            radius: 8
                            color: Utils.alpha(Theme.secondary, 0.16)
                            Text {
                                anchors.centerIn: parent
                                text: "󰍛"
                                font.family: Config.iconFontFamily
                                font.pixelSize: 14
                                color: Theme.secondary
                            }
                        }
                        Text {
                            text: "RAM"
                            font.family: Config.fontFamily
                            font.pixelSize: 13
                            font.weight: Font.Medium
                            color: Theme.onSurface
                            Layout.alignment: Qt.AlignVCenter
                        }
                        Text {
                            visible: text !== ""
                            text: root.memDetail
                            font.family: Config.fontFamily
                            font.pixelSize: 11
                            color: Utils.alpha(Theme.onSurfaceVariant, 0.9)
                            elide: Text.ElideRight
                            Layout.maximumWidth: 210
                            Layout.alignment: Qt.AlignVCenter
                        }
                        Item { Layout.fillWidth: true }
                        Text {
                            text: root.mem + "%"
                            font.family: Config.fontFamily
                            font.pixelSize: 13
                            font.weight: Font.DemiBold
                            color: Theme.onSurface
                            Layout.alignment: Qt.AlignVCenter
                        }
                    }
                    Rectangle {
                        width: parent.width
                        height: 6
                        radius: 3
                        color: Utils.alpha(Theme.surfaceContainerHighest, 0.9)
                        Rectangle {
                            width: parent.width * Utils.clamp(root.mem / 100, 0, 1)
                            height: parent.height
                            radius: 3
                            color: Theme.secondary
                            Behavior on width { NumberAnimation { duration: 280; easing.type: Easing.OutCubic } }
                        }
                    }
                }

                // ----- GPU -----
                Column {
                    width: parent.width
                    spacing: 5

                    RowLayout {
                        width: parent.width
                        spacing: 9

                        Rectangle {
                            Layout.preferredWidth: 26
                            Layout.preferredHeight: 26
                            radius: 8
                            color: Utils.alpha(Theme.tertiary, 0.16)
                            Text {
                                anchors.centerIn: parent
                                text: "󰢮"
                                font.family: Config.iconFontFamily
                                font.pixelSize: 14
                                color: Theme.tertiary
                            }
                        }
                        Text {
                            text: "GPU"
                            font.family: Config.fontFamily
                            font.pixelSize: 13
                            font.weight: Font.Medium
                            color: Theme.onSurface
                            Layout.alignment: Qt.AlignVCenter
                        }
                        Text {
                            visible: text !== ""
                            text: root.gpuDetail
                            font.family: Config.fontFamily
                            font.pixelSize: 11
                            color: Utils.alpha(Theme.onSurfaceVariant, 0.9)
                            elide: Text.ElideRight
                            Layout.maximumWidth: 240
                            Layout.alignment: Qt.AlignVCenter
                        }
                        Item { Layout.fillWidth: true }
                        Text {
                            text: root.gpuPresent ? root.gpu + "%" : "—"
                            font.family: Config.fontFamily
                            font.pixelSize: 13
                            font.weight: Font.DemiBold
                            color: root.gpuPresent ? Theme.onSurface : Utils.alpha(Theme.onSurfaceVariant, 0.8)
                            Layout.alignment: Qt.AlignVCenter
                        }
                    }
                    Rectangle {
                        width: parent.width
                        height: 6
                        radius: 3
                        color: Utils.alpha(Theme.surfaceContainerHighest, 0.9)
                        Rectangle {
                            width: root.gpuPresent ? parent.width * Utils.clamp(root.gpu / 100, 0, 1) : 0
                            height: parent.height
                            radius: 3
                            color: Theme.tertiary
                            Behavior on width { NumberAnimation { duration: 280; easing.type: Easing.OutCubic } }
                        }
                    }
                }

                Text {
                    width: parent.width
                    horizontalAlignment: Text.AlignHCenter
                    text: "Esc ou clique fora para fechar"
                    font.family: Config.fontFamily
                    font.pixelSize: 10
                    color: Utils.alpha(Theme.onSurfaceVariant, 0.55)
                }
            }
        }
    }
}
