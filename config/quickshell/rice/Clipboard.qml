import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import "Theme.js" as Theme
import "Config.js" as Config
import "Utils.js" as Utils

// Seletor de histórico do clipboard (cliphist).
PanelWindow {
    id: root

    property bool opened: false
    property real reveal: 0
    property var entries: []
    property var results: []
    property int selected: 0
    property bool loading: false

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
    WlrLayershell.namespace: "rice-clipboard"
    WlrLayershell.keyboardFocus: opened ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
    focusable: opened

    function toggle() { if (opened) close(); else open(); }
    function open() {
        if (opened) return;
        opened = true;
    }
    function close() {
        if (!opened) return;
        opened = false;
        searchInput.focus = false;
    }

    function reload() {
        entries = [];
        results = [];
        selected = 0;
        loading = true;
        listProc.running = true;
    }

    function parseList(text) {
        loading = false;
        var lines = (text || "").split("\n");
        var arr = [];
        for (var i = 0; i < lines.length; i++) {
            var line = lines[i];
            if (line === "") continue;
            var tab = line.indexOf("\t");
            var id = tab > 0 ? line.substring(0, tab) : line;
            var preview = tab > 0 ? line.substring(tab + 1) : line;
            if (preview.trim() === "") preview = "(vazio)";
            arr.push({ id: id, line: line, preview: preview });
        }
        entries = arr.slice(0, Config.clipboardMaxEntries);
        updateResults();
    }

    function updateResults() {
        var q = searchInput.text.trim();
        var out = [];
        for (var i = 0; i < entries.length; i++) {
            var e = entries[i];
            if (q === "") {
                out.push(e);
            } else {
                var sc = Utils.fuzzyScore(q, e.preview);
                if (sc > 0) out.push({ id: e.id, line: e.line, preview: e.preview, score: sc });
            }
        }
        if (q !== "") out.sort((a, b) => b.score - a.score);
        results = out.slice(0, 50);
        selected = 0;
        list.positionViewAtBeginning();
    }

    function moveSelection(delta) {
        if (results.length === 0) return;
        selected = Utils.clamp(selected + delta, 0, results.length - 1);
        list.positionViewAtIndex(selected, ListView.Contain);
    }

    function copyIndex(i) {
        if (i < 0 || i >= results.length) return;
        var e = results[i];
        close();
        copyProc.command = ["bash", "-c", "printf '%s\\n' \"$1\" | cliphist decode | wl-copy", "_", e.line];
        copyProc.running = true;
    }

    onOpenedChanged: {
        if (opened) {
            reveal = 0;
            openAnim.restart();
            searchInput.text = "";
            reload();
            focusTimer.restart();
        } else {
            searchInput.focus = false;
        }
    }

    IpcHandler {
        target: "clipboard"
        function toggle(): void { root.toggle(); }
        function open(): void { root.open(); }
        function close(): void { root.close(); }
    }

    Process {
        id: listProc
        command: ["bash", "-c", "cliphist list 2>/dev/null"]
        stdout: StdioCollector {
            id: listOut
            onStreamFinished: root.parseList(listOut.text)
        }
    }
    Process {
        id: copyProc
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
        onTriggered: {
            if (root.opened) {
                searchInput.forceActiveFocus();
                list.positionViewAtBeginning();
            }
        }
    }

    Rectangle {
        anchors.fill: parent
        color: Utils.alpha(Theme.scrim, 0.45 * root.reveal)
        MouseArea {
            anchors.fill: parent
            onClicked: root.close()
        }
    }

    Rectangle {
        id: card
        width: Config.clipboardWidth
        height: contentCol.implicitHeight + 20
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.top: parent.top
        anchors.topMargin: Config.clipboardTopMargin
        radius: 18
        color: Utils.alpha(Theme.surfaceContainerHigh, 0.98)
        border.width: 1
        border.color: Utils.alpha(Theme.primary, 0.35)
        opacity: root.reveal
        scale: 0.97 + 0.03 * root.reveal

        MouseArea {
            anchors.fill: parent
            acceptedButtons: Qt.AllButtons
            onWheel: (w) => {}
        }

        Column {
            id: contentCol
            x: 10
            y: 10
            width: parent.width - 20
            spacing: 8

            // Busca
            Rectangle {
                width: parent.width
                height: 44
                radius: 12
                color: Utils.alpha(Theme.surfaceContainerHighest, 0.9)
                border.width: 1
                border.color: searchInput.activeFocus
                    ? Utils.alpha(Theme.primary, 0.75)
                    : Utils.alpha(Theme.outlineVariant, 0.5)

                Row {
                    anchors.fill: parent
                    anchors.leftMargin: 14
                    anchors.rightMargin: 12
                    spacing: 10

                    Text {
                        anchors.verticalCenter: parent.verticalCenter
                        text: "󰍉"
                        font.family: Config.iconFontFamily
                        font.pixelSize: 16
                        color: Theme.primary
                    }

                    Item {
                        width: parent.width - 40
                        height: parent.height

                        TextInput {
                            id: searchInput
                            anchors.verticalCenter: parent.verticalCenter
                            width: parent.width
                            color: Theme.onSurface
                            selectionColor: Theme.primaryContainer
                            selectedTextColor: Theme.onPrimaryContainer
                            font.family: Config.fontFamily
                            font.pixelSize: 15
                            clip: true
                            selectByMouse: true

                            onTextChanged: root.updateResults()

                            Keys.onPressed: (event) => {
                                if (event.key === Qt.Key_Escape) {
                                    root.close();
                                    event.accepted = true;
                                } else if (event.key === Qt.Key_Up || (event.key === Qt.Key_Tab && (event.modifiers & Qt.ShiftModifier))) {
                                    root.moveSelection(-1);
                                    event.accepted = true;
                                } else if (event.key === Qt.Key_Down || event.key === Qt.Key_Tab) {
                                    root.moveSelection(1);
                                    event.accepted = true;
                                } else if (event.key === Qt.Key_PageUp) {
                                    root.moveSelection(-6);
                                    event.accepted = true;
                                } else if (event.key === Qt.Key_PageDown) {
                                    root.moveSelection(6);
                                    event.accepted = true;
                                } else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) {
                                    root.copyIndex(root.selected);
                                    event.accepted = true;
                                }
                            }
                        }

                        Text {
                            visible: searchInput.text === ""
                            anchors.verticalCenter: parent.verticalCenter
                            text: "Filtrar histórico do clipboard..."
                            font.family: Config.fontFamily
                            font.pixelSize: 15
                            color: Utils.alpha(Theme.onSurfaceVariant, 0.6)
                        }
                    }
                }
            }

            // Lista
            ListView {
                id: list
                width: parent.width
                height: Math.min(root.results.length, 9) * 44
                visible: root.results.length > 0
                clip: true
                spacing: 2
                model: root.results
                boundsBehavior: Flickable.StopAtBounds

                delegate: Rectangle {
                    id: rowItem
                    required property var modelData
                    required property int index
                    readonly property bool isSelected: index === root.selected

                    width: list.width
                    height: 42
                    radius: 10
                    color: isSelected
                        ? Utils.alpha(Theme.primaryContainer, 0.92)
                        : (rowMouse.containsMouse ? Utils.alpha(Theme.primary, 0.12) : "transparent")

                    Behavior on color { ColorAnimation { duration: 70 } }

                    Row {
                        anchors.fill: parent
                        anchors.leftMargin: 12
                        anchors.rightMargin: 12
                        spacing: 10

                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            text: "󰅇"
                            font.family: Config.iconFontFamily
                            font.pixelSize: 15
                            color: rowItem.isSelected ? Theme.onPrimaryContainer : Theme.primary
                        }
                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            width: parent.width - 40
                            text: rowItem.modelData.preview.replace(/\s+/g, " ").trim()
                            elide: Text.ElideRight
                            maximumLineCount: 1
                            font.family: Config.fontFamily
                            font.pixelSize: 13
                            color: rowItem.isSelected ? Theme.onPrimaryContainer : Theme.onSurface
                        }
                    }

                    MouseArea {
                        id: rowMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        onClicked: root.copyIndex(rowItem.index)
                        onEntered: root.selected = rowItem.index
                    }
                }
            }

            // Vazio / carregando
            Item {
                width: parent.width
                height: root.results.length === 0 ? 64 : 0
                visible: root.results.length === 0

                Text {
                    anchors.centerIn: parent
                    text: root.loading ? "Carregando..." : (root.entries.length === 0 ? "Histórico do clipboard vazio" : "Nenhuma entrada encontrada")
                    font.family: Config.fontFamily
                    font.pixelSize: 13
                    color: Utils.alpha(Theme.onSurfaceVariant, 0.85)
                }
            }

            // Rodapé
            Item {
                width: parent.width
                height: 20

                Text {
                    anchors.left: parent.left
                    anchors.leftMargin: 4
                    anchors.verticalCenter: parent.verticalCenter
                    text: "↑↓ navegar   ↵ copiar   esc fechar"
                    font.family: Config.fontFamily
                    font.pixelSize: 11
                    color: Utils.alpha(Theme.onSurfaceVariant, 0.65)
                }
                Text {
                    anchors.right: parent.right
                    anchors.rightMargin: 4
                    anchors.verticalCenter: parent.verticalCenter
                    text: root.results.length + (root.results.length === 1 ? " item" : " itens")
                    font.family: Config.fontFamily
                    font.pixelSize: 11
                    color: Utils.alpha(Theme.onSurfaceVariant, 0.65)
                }
            }
        }
    }
}
