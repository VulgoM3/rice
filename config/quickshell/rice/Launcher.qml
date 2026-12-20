import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import "Theme.js" as Theme
import "Config.js" as Config
import "Utils.js" as Utils

// Launcher de aplicativos (DesktopEntries) com busca por teclado.
PanelWindow {
    id: root

    property bool opened: false
    property real reveal: 0
    property var rawApps: []
    property var results: []
    property int selected: 0

    signal appsRefreshed()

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
    WlrLayershell.namespace: "rice-launcher"
    WlrLayershell.keyboardFocus: opened ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
    focusable: opened

    function toggle() { if (opened) close(); else open(); }
    function open() {
        if (opened) return;
        opened = true;
        refreshApps();
        searchInput.text = "";
        root.updateResults();
        root.reveal = 0;
        openAnim.restart();
        focusTimer.restart();
    }
    function close() {
        if (!opened) return;
        opened = false;
        searchInput.focus = false;
    }

    function refreshApps() {
        rawApps = DesktopEntries.applications.values.filter(a => !a.noDisplay && a.name !== "");
        if (opened) updateResults();
    }

    function computeResults(q) {
        q = (q || "").trim();
        var out = [];
        for (var i = 0; i < rawApps.length; i++) {
            var a = rawApps[i];
            var hay = a.name + " " + (a.genericName || "") + " " + (a.comment || "") + " " +
                      (a.keywords || "") + " " + (a.id || "");
            var sc = Utils.fuzzyScore(q, hay);
            var ns = Utils.fuzzyScore(q, a.name);
            if (ns > 0) sc += ns * 2;
            if (sc > 0) out.push({ entry: a, score: sc });
        }
        out.sort((x, y) => (y.score - x.score) || x.entry.name.localeCompare(y.entry.name));
        return out.slice(0, Config.launcherMaxResults);
    }

    function updateResults() {
        results = computeResults(searchInput.text);
        selected = 0;
        list.positionViewAtBeginning();
    }

    function moveSelection(delta) {
        if (results.length === 0) return;
        selected = Utils.clamp(selected + delta, 0, results.length - 1);
        list.positionViewAtIndex(selected, ListView.Contain);
    }

    function iconFor(entry) {
        var name = entry.icon || "";
        if (name.charAt(0) === "/") return "file://" + name;
        if (name !== "" && Quickshell.hasThemeIcon(name)) return Quickshell.iconPath(name);
        return Quickshell.iconPath("application-x-executable");
    }

    function launchIndex(i) {
        if (i < 0 || i >= results.length) return;
        var entry = results[i].entry;
        close();
        if (!entry) return;
        if (entry.runInTerminal) {
            Quickshell.execDetached(["kitty", "-e", "bash", "-lc", entry.command || entry.execString]);
        } else {
            entry.execute();
        }
    }

    onOpenedChanged: {
        if (opened) {
            refreshApps();
            searchInput.text = "";
            updateResults();
            reveal = 0;
            openAnim.restart();
            focusTimer.restart();
        } else {
            searchInput.focus = false;
        }
    }

    IpcHandler {
        target: "launcher"
        function toggle(): void { root.toggle(); }
        function open(): void { root.open(); }
        function close(): void { root.close(); }
    }

    Connections {
        target: DesktopEntries.applications
        function onValuesChanged() { if (root.opened) root.refreshApps(); }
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

    // Fundo escurecido (clique fora fecha)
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
        width: Config.launcherWidth
        height: contentCol.implicitHeight + 20
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.top: parent.top
        anchors.topMargin: Config.launcherTopMargin
        radius: 20
        color: Utils.alpha(Theme.surfaceContainerHigh, 0.90)
        border.width: 1
        border.color: Utils.alpha(Theme.primary, 0.4)
        opacity: root.reveal
        scale: 0.97 + 0.03 * root.reveal

        MouseArea {
            anchors.fill: parent
            acceptedButtons: Qt.AllButtons
            onWheel: (w) => {}
        }

        // brilho sutil na borda superior (efeito de vidro)
        Rectangle {
            anchors.top: parent.top
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.topMargin: 1
            anchors.leftMargin: 18
            anchors.rightMargin: 18
            height: 1
            radius: 1
            color: Utils.alpha(Theme.onSurface, 0.07)
        }

        Column {
            id: contentCol
            x: 10
            y: 10
            width: parent.width - 20
            spacing: 8

            // Campo de busca
            Rectangle {
                width: parent.width
                height: 46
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
                        font.pixelSize: 17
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
                            font.pixelSize: 16
                            clip: true
                            selectByMouse: true

                            onTextChanged: {
                                root.updateResults();
                            }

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
                                    root.moveSelection(-5);
                                    event.accepted = true;
                                } else if (event.key === Qt.Key_PageDown) {
                                    root.moveSelection(5);
                                    event.accepted = true;
                                } else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) {
                                    root.launchIndex(root.selected);
                                    event.accepted = true;
                                }
                            }
                        }

                        Text {
                            visible: searchInput.text === ""
                            anchors.verticalCenter: parent.verticalCenter
                            text: "Buscar aplicativos..."
                            font.family: Config.fontFamily
                            font.pixelSize: 16
                            color: Utils.alpha(Theme.onSurfaceVariant, 0.6)
                        }
                    }
                }
            }

            // Lista de resultados
            ListView {
                id: list
                width: parent.width
                height: Math.min(root.results.length, Config.launcherMaxResults) * 52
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
                    height: 50
                    radius: 11
                    color: isSelected
                        ? Utils.alpha(Theme.primaryContainer, 0.92)
                        : (rowMouse.containsMouse ? Utils.alpha(Theme.primary, 0.12) : "transparent")

                    Behavior on color { ColorAnimation { duration: 70 } }

                    Row {
                        anchors.fill: parent
                        anchors.leftMargin: 12
                        anchors.rightMargin: 12
                        spacing: 12

                        Rectangle {
                            anchors.verticalCenter: parent.verticalCenter
                            width: 38
                            height: 38
                            radius: 11
                            color: rowItem.isSelected
                                ? Utils.alpha(Theme.onPrimaryContainer, 0.12)
                                : Utils.alpha(Theme.surfaceContainerHighest, 0.55)
                            border.width: 1
                            border.color: rowItem.isSelected
                                ? Utils.alpha(Theme.onPrimaryContainer, 0.18)
                                : Utils.alpha(Theme.outlineVariant, 0.35)

                            Image {
                                anchors.centerIn: parent
                                width: 26
                                height: 26
                                sourceSize.width: 32
                                sourceSize.height: 32
                                smooth: true
                                source: root.iconFor(rowItem.modelData.entry)
                            }
                        }

                        Column {
                            anchors.verticalCenter: parent.verticalCenter
                            width: parent.width - 50
                            spacing: 2

                            Text {
                                width: parent.width
                                text: rowItem.modelData.entry.name
                                elide: Text.ElideRight
                                font.family: Config.fontFamily
                                font.pixelSize: 14
                                font.weight: Font.Medium
                                color: rowItem.isSelected ? Theme.onPrimaryContainer : Theme.onSurface
                            }
                            Text {
                                width: parent.width
                                visible: text !== ""
                                text: rowItem.modelData.entry.comment || rowItem.modelData.entry.genericName || rowItem.modelData.entry.id
                                elide: Text.ElideRight
                                font.family: Config.fontFamily
                                font.pixelSize: 12
                                color: rowItem.isSelected
                                    ? Utils.alpha(Theme.onPrimaryContainer, 0.8)
                                    : Utils.alpha(Theme.onSurfaceVariant, 0.85)
                            }
                        }
                    }

                    MouseArea {
                        id: rowMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        onClicked: root.launchIndex(rowItem.index)
                        onEntered: root.selected = rowItem.index
                    }
                }
            }

            // Sem resultados
            Item {
                width: parent.width
                height: root.results.length === 0 ? 84 : 0
                visible: root.results.length === 0

                Column {
                    anchors.centerIn: parent
                    spacing: 6

                    Text {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: "󰍉"
                        font.family: Config.iconFontFamily
                        font.pixelSize: 26
                        color: Utils.alpha(Theme.onSurfaceVariant, 0.5)
                    }
                    Text {
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: "Nenhum aplicativo encontrado"
                        font.family: Config.fontFamily
                        font.pixelSize: 13
                        color: Utils.alpha(Theme.onSurfaceVariant, 0.85)
                    }
                }
            }

            // Rodapé com dicas de teclado
            Item {
                width: parent.width
                height: 22

                Row {
                    anchors.left: parent.left
                    anchors.leftMargin: 4
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: 5

                    Rectangle {
                        y: 2
                        width: 28; height: 18; radius: 5
                        color: Utils.alpha(Theme.surfaceContainerHighest, 0.75)
                        border.width: 1
                        border.color: Utils.alpha(Theme.outlineVariant, 0.5)
                        Text {
                            anchors.centerIn: parent
                            text: "↑↓"
                            font.family: Config.fontFamily
                            font.pixelSize: 10
                            color: Utils.alpha(Theme.onSurfaceVariant, 0.95)
                        }
                    }
                    Text {
                        y: 2; height: 18
                        verticalAlignment: Text.AlignVCenter
                        text: "navegar"
                        font.family: Config.fontFamily
                        font.pixelSize: 11
                        color: Utils.alpha(Theme.onSurfaceVariant, 0.7)
                    }
                    Item { width: 4; height: 1 }
                    Rectangle {
                        y: 2
                        width: 22; height: 18; radius: 5
                        color: Utils.alpha(Theme.surfaceContainerHighest, 0.75)
                        border.width: 1
                        border.color: Utils.alpha(Theme.outlineVariant, 0.5)
                        Text {
                            anchors.centerIn: parent
                            text: "↵"
                            font.family: Config.fontFamily
                            font.pixelSize: 10
                            color: Utils.alpha(Theme.onSurfaceVariant, 0.95)
                        }
                    }
                    Text {
                        y: 2; height: 18
                        verticalAlignment: Text.AlignVCenter
                        text: "abrir"
                        font.family: Config.fontFamily
                        font.pixelSize: 11
                        color: Utils.alpha(Theme.onSurfaceVariant, 0.7)
                    }
                    Item { width: 4; height: 1 }
                    Rectangle {
                        y: 2
                        width: 30; height: 18; radius: 5
                        color: Utils.alpha(Theme.surfaceContainerHighest, 0.75)
                        border.width: 1
                        border.color: Utils.alpha(Theme.outlineVariant, 0.5)
                        Text {
                            anchors.centerIn: parent
                            text: "esc"
                            font.family: Config.fontFamily
                            font.pixelSize: 10
                            color: Utils.alpha(Theme.onSurfaceVariant, 0.95)
                        }
                    }
                    Text {
                        y: 2; height: 18
                        verticalAlignment: Text.AlignVCenter
                        text: "fechar"
                        font.family: Config.fontFamily
                        font.pixelSize: 11
                        color: Utils.alpha(Theme.onSurfaceVariant, 0.7)
                    }
                }
                Text {
                    anchors.right: parent.right
                    anchors.rightMargin: 4
                    anchors.verticalCenter: parent.verticalCenter
                    text: root.results.length + (root.results.length === 1 ? " resultado" : " resultados")
                    font.family: Config.fontFamily
                    font.pixelSize: 11
                    color: Utils.alpha(Theme.onSurfaceVariant, 0.65)
                }
            }
        }
    }

    Component.onCompleted: refreshApps()
}
