import QtQuick
import QtQuick.Window

// A janela cobre o ecrã inteiro: o fundo escurece (opcional) e a caixa
// fica sempre no mesmo sítio. Clicar fora da caixa fecha o Searchlight.
Window {
    id: win
    readonly property var cfg: backend.config
    readonly property bool dark: cfg.dark
    readonly property color fg: dark ? "#ffffff" : "#1e1e1e"
    readonly property color fgDim: dark ? Qt.rgba(1, 1, 1, 0.55) : Qt.rgba(0, 0, 0, 0.55)
    readonly property color line: dark ? Qt.rgba(1, 1, 1, 0.08) : Qt.rgba(0, 0, 0, 0.08)
    readonly property color accent: "#3584e4"
    readonly property int maxRows: cfg.max_visible_rows || 9
    readonly property int rowHeight: 52
    property bool settingsOpen: false
    // última posição conhecida do rato (coordenadas da janela); null ao abrir.
    // Serve para distinguir "o rato mexeu-se" de "a lista mudou por baixo do rato parado".
    property var lastMouse: null

    visible: false
    color: "transparent"
    title: "Searchlight"
    flags: Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint | Qt.Tool

    function toggle() {
        if (visible) { hide(); return }
        openWith("")
    }

    // abre já com texto (usado quando se escreve no ambiente de trabalho)
    function openWith(text) {
        if (!visible) {
            const s = screen
            x = s.virtualX
            y = s.virtualY
            width = s.width
            height = s.height
            dimLayer.opacity = 0
            show()
            fadeIn.restart()
        }
        settingsOpen = false
        input.text = text
        input.cursorPosition = text.length
        backend.search(text)
        list.currentIndex = 0
        lastMouse = null
        raise()
        requestActivate()
        input.forceActiveFocus()
    }

    onActiveChanged: if (!active && visible) hide()

    Connections {
        target: backend
        function onHideRequested() { win.hide() }
        function onSettingsRequested() { win.settingsOpen = true }
    }

    // ---------------------------------------------------------------- fundo
    Rectangle {
        id: dimLayer
        anchors.fill: parent
        color: Qt.rgba(0, 0, 0, cfg.dim)
        NumberAnimation on opacity { id: fadeIn; running: false; from: 0; to: 1; duration: 160 }
    }
    MouseArea {
        anchors.fill: parent
        onClicked: win.hide()
    }

    // ---------------------------------------------------------------- componentes
    component SlSlider: Item {
        id: sl
        property string label
        property string key
        property real from: 0
        property real to: 1
        property real step: 0.01
        property var format: (v) => Math.round(v * 100) + " %"
        readonly property real value: Number(win.cfg[key])
        readonly property real pos: Math.max(0, Math.min(1, (value - from) / (to - from)))
        width: parent.width
        height: 46

        Text {
            id: lbl
            text: sl.label
            color: win.fg
            font.pixelSize: 14
            anchors.left: parent.left
            anchors.top: parent.top
        }
        Text {
            text: sl.format(sl.value)
            color: win.fgDim
            font.pixelSize: 13
            anchors.right: parent.right
            anchors.top: parent.top
        }
        Item {
            id: track
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.bottom: parent.bottom
            anchors.bottomMargin: 4
            height: 20

            Rectangle {
                anchors.verticalCenter: parent.verticalCenter
                width: parent.width; height: 4; radius: 2
                color: win.dark ? Qt.rgba(1, 1, 1, 0.15) : Qt.rgba(0, 0, 0, 0.12)
            }
            Rectangle {
                anchors.verticalCenter: parent.verticalCenter
                width: sl.pos * parent.width; height: 4; radius: 2
                color: win.accent
            }
            Rectangle {
                x: sl.pos * (parent.width - width)
                anchors.verticalCenter: parent.verticalCenter
                width: 18; height: 18; radius: 9
                color: "white"
                border.color: Qt.rgba(0, 0, 0, 0.2)
            }
            MouseArea {
                anchors.fill: parent
                anchors.margins: -6
                preventStealing: true
                function setFrom(mx) {
                    let p = Math.max(0, Math.min(1, (mx - 6) / track.width))
                    let v = sl.from + p * (sl.to - sl.from)
                    v = Math.round(v / sl.step) * sl.step
                    backend.setConfig(sl.key, Number(v.toFixed(4)))
                }
                onPressed: (m) => setFrom(m.x)
                onPositionChanged: (m) => { if (pressed) setFrom(m.x) }
            }
        }
    }

    component SlSwitch: Item {
        id: sw
        property string label
        property string key
        readonly property bool on: !!win.cfg[key]
        width: parent.width
        height: 34

        Text {
            text: sw.label
            color: win.fg
            font.pixelSize: 14
            anchors.left: parent.left
            anchors.verticalCenter: parent.verticalCenter
        }
        Rectangle {
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            width: 44; height: 24; radius: 12
            color: sw.on ? win.accent : (win.dark ? Qt.rgba(1, 1, 1, 0.18) : Qt.rgba(0, 0, 0, 0.15))
            Behavior on color { ColorAnimation { duration: 120 } }
            Rectangle {
                width: 20; height: 20; radius: 10
                y: 2
                x: sw.on ? parent.width - width - 2 : 2
                color: "white"
                Behavior on x { NumberAnimation { duration: 120 } }
            }
        }
        MouseArea {
            anchors.fill: parent
            onClicked: backend.setConfig(sw.key, !sw.on)
        }
    }

    // ---------------------------------------------------------------- caixa
    Rectangle {
        id: card
        objectName: "card"
        width: cfg.width
        x: (win.width - width) / 2
        y: Math.round(win.height * cfg.top)
        height: column.implicitHeight
        radius: cfg.radius
        color: win.dark ? Qt.rgba(0.14, 0.14, 0.14, cfg.opacity)
                        : Qt.rgba(0.98, 0.98, 0.98, cfg.opacity)
        border.width: 1
        border.color: win.dark ? Qt.rgba(1, 1, 1, 0.10) : Qt.rgba(0, 0, 0, 0.10)

        // impede que cliques na caixa cheguem ao fundo (que fecha a janela)
        MouseArea { anchors.fill: parent }

        Column {
            id: column
            width: parent.width

            // ---- campo de pesquisa
            Item {
                width: parent.width
                height: 64

                Image {
                    id: searchIcon
                    anchors.left: parent.left
                    anchors.leftMargin: 22
                    anchors.verticalCenter: parent.verticalCenter
                    width: 24; height: 24
                    sourceSize: Qt.size(48, 48)
                    source: "image://icons/" + encodeURIComponent("edit-find-symbolic|system-search-symbolic|edit-find")
                    opacity: 0.7
                }

                TextInput {
                    id: input
                    anchors.left: searchIcon.right
                    anchors.leftMargin: 14
                    anchors.right: gear.left
                    anchors.rightMargin: 12
                    anchors.verticalCenter: parent.verticalCenter
                    font.pixelSize: 22
                    color: win.fg
                    selectionColor: win.accent
                    selectedTextColor: "white"
                    clip: true
                    focus: true

                    Text {
                        anchors.fill: parent
                        verticalAlignment: Text.AlignVCenter
                        text: "Escreve para pesquisar…"
                        font: input.font
                        color: win.fgDim
                        visible: input.text.length === 0
                    }

                    onTextChanged: {
                        win.settingsOpen = false
                        backend.search(text)
                        list.currentIndex = 0
                    }

                    Keys.onPressed: (e) => {
                        if (e.key === Qt.Key_Escape) {
                            if (win.settingsOpen) win.settingsOpen = false
                            else win.hide()
                            e.accepted = true
                        } else if (win.settingsOpen) {
                            return
                        } else if (e.key === Qt.Key_Down || e.key === Qt.Key_Tab) {
                            list.currentIndex = Math.min(list.currentIndex + 1, list.count - 1); e.accepted = true
                        } else if (e.key === Qt.Key_Up || e.key === Qt.Key_Backtab) {
                            list.currentIndex = Math.max(list.currentIndex - 1, 0); e.accepted = true
                        } else if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter) {
                            backend.activate(list.currentIndex); e.accepted = true
                        }
                    }
                }

                // botão de definições
                Rectangle {
                    id: gear
                    anchors.right: parent.right
                    anchors.rightMargin: 14
                    anchors.verticalCenter: parent.verticalCenter
                    width: 36; height: 36; radius: 18
                    color: win.settingsOpen || gearMouse.containsMouse
                           ? (win.dark ? Qt.rgba(1, 1, 1, 0.12) : Qt.rgba(0, 0, 0, 0.08))
                           : "transparent"
                    Image {
                        anchors.centerIn: parent
                        width: 20; height: 20
                        sourceSize: Qt.size(40, 40)
                        source: "image://icons/" + encodeURIComponent("configure|preferences-system-symbolic|emblem-system-symbolic|preferences-system")
                        opacity: 0.75
                    }
                    MouseArea {
                        id: gearMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        onClicked: { win.settingsOpen = !win.settingsOpen; input.forceActiveFocus() }
                    }
                }
            }

            // ---- separador
            Rectangle {
                width: parent.width
                height: 1
                visible: win.settingsOpen || list.count > 0
                color: win.line
            }

            // ---- definições
            Column {
                id: settings
                visible: win.settingsOpen
                width: parent.width - 44
                x: 22
                topPadding: 14
                bottomPadding: 16
                spacing: 10

                SlSlider { label: "Opacidade da caixa"; key: "opacity"; from: 0.2; to: 1 }
                SlSlider { label: "Escurecer o fundo"; key: "dim"; from: 0; to: 0.8 }
                SlSlider {
                    label: "Largura"; key: "width"; from: 480; to: 1100; step: 10
                    format: (v) => Math.round(v) + " px"
                }
                SlSlider { label: "Distância ao topo"; key: "top"; from: 0.05; to: 0.5 }
                SlSlider {
                    label: "Cantos arredondados"; key: "radius"; from: 0; to: 32; step: 1
                    format: (v) => Math.round(v) + " px"
                }
                SlSwitch { label: "Tema escuro"; key: "dark" }
                SlSwitch { label: "Desfoque por trás da caixa"; key: "blur" }
                SlSwitch { label: "Pesquisar ficheiros"; key: "file_search" }
                SlSwitch { label: "Substituir o KRunner"; key: "replace_krunner" }
                Text {
                    width: parent.width
                    visible: !!win.cfg.replace_krunner
                    text: backend.krunnerStatus
                    color: win.fgDim
                    font.pixelSize: 12
                    wrapMode: Text.WordWrap
                }
                Text {
                    width: parent.width
                    horizontalAlignment: Text.AlignRight
                    text: "Searchlight " + backend.version
                    color: win.fgDim
                    font.pixelSize: 11
                }
            }

            // ---- resultados
            ListView {
                id: list
                visible: !win.settingsOpen
                width: parent.width
                height: visible && count > 0 ? Math.min(count, win.maxRows) * win.rowHeight + 16 : 0
                topMargin: 8
                bottomMargin: 8
                interactive: false
                clip: true
                model: backend.results
                currentIndex: 0
                highlightMoveDuration: 80

                highlight: Item {
                    Rectangle {
                        anchors.fill: parent
                        anchors.leftMargin: 8
                        anchors.rightMargin: 8
                        radius: 10
                        color: win.dark ? Qt.rgba(1, 1, 1, 0.10) : Qt.rgba(0, 0, 0, 0.07)
                    }
                }

                delegate: Item {
                    required property var modelData
                    required property int index
                    width: list.width
                    height: win.rowHeight

                    MouseArea {
                        anchors.fill: parent
                        hoverEnabled: true
                        // só segue o rato quando ele se mexe de verdade; se os resultados
                        // aparecem por baixo do rato parado, fica selecionada a primeira opção
                        onPositionChanged: (m) => {
                            const p = mapToItem(null, m.x, m.y)
                            const last = win.lastMouse
                            win.lastMouse = Qt.point(p.x, p.y)
                            if (last !== null && (last.x !== p.x || last.y !== p.y))
                                list.currentIndex = index
                        }
                        onClicked: backend.activate(index)
                    }

                    Image {
                        id: icon
                        x: 22
                        anchors.verticalCenter: parent.verticalCenter
                        width: 32; height: 32
                        sourceSize: Qt.size(64, 64)
                        source: modelData.icon
                        asynchronous: true
                    }

                    Column {
                        anchors.left: icon.right
                        anchors.leftMargin: 14
                        anchors.right: parent.right
                        anchors.rightMargin: 22
                        anchors.verticalCenter: parent.verticalCenter
                        spacing: 1

                        Text {
                            width: parent.width
                            text: modelData.title
                            color: win.fg
                            font.pixelSize: modelData.kind === "calc" ? 20 : 15
                            font.weight: modelData.kind === "calc" ? Font.DemiBold : Font.Normal
                            elide: Text.ElideRight
                        }
                        Text {
                            width: parent.width
                            text: modelData.subtitle
                            visible: text.length > 0
                            color: win.fgDim
                            font.pixelSize: 12
                            elide: Text.ElideMiddle
                        }
                    }
                }
            }
        }
    }
}
