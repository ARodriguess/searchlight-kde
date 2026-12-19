import QtQuick
import QtQuick.Window
import QtQuick.Controls.Basic as QQC
import org.kde.kirigami as Kirigami
import org.searchlight

// A janela cobre o ecrã inteiro: o fundo escurece (opcional) e a caixa
// fica sempre no mesmo sítio. Clicar fora da caixa fecha o Searchlight.
Window {
    id: win
    readonly property var cfg: JSON.parse(backend.options)
    readonly property var results: JSON.parse(backend.results)

    // ---- cores: por omissão vêm do esquema de cores do Plasma (Kirigami.Theme) e
    // mudam sozinhas quando se troca de tema; com follow_theme desligado usa-se o modo manual.
    Kirigami.Theme.colorSet: Kirigami.Theme.Window
    Kirigami.Theme.inherit: false
    readonly property bool follow: cfg.follow_theme !== false
    readonly property color themeBg: Kirigami.Theme.backgroundColor
    readonly property bool dark: follow ? (0.299 * themeBg.r + 0.587 * themeBg.g + 0.114 * themeBg.b) < 0.5
                                        : !!cfg.dark
    readonly property color fg: follow ? Kirigami.Theme.textColor : (dark ? "#ffffff" : "#1e1e1e")
    readonly property color accent: follow ? Kirigami.Theme.highlightColor : "#3584e4"
    readonly property color accentText: follow ? Kirigami.Theme.highlightedTextColor : "white"
    readonly property color cardBg: follow ? themeBg : (dark ? Qt.rgba(0.14, 0.14, 0.14, 1) : Qt.rgba(0.98, 0.98, 0.98, 1))
    readonly property color fgDim: alpha(fg, 0.55)
    readonly property color line: alpha(fg, 0.08)
    readonly property color hover: alpha(fg, dark ? 0.12 : 0.08)
    readonly property color selection: follow ? alpha(accent, 0.35) : alpha(fg, dark ? 0.10 : 0.07)
    function alpha(c, a) { return Qt.rgba(c.r, c.g, c.b, a) }

    // idioma: o Rust decide (opção "language", por omissão o do Plasma) e o QML escolhe o texto
    readonly property bool en: backend.lang === "en"
    function t(pt, en) { return win.en ? en : pt }

    // ---- cantos: os do efeito Rounded Corners do KWin, se estiver ativo e a opção ligada
    readonly property bool kwinCorners: backend.kwinRadius >= 0
    readonly property bool followCorners: kwinCorners && cfg.follow_corners !== false
    readonly property int radius: followCorners ? backend.kwinRadius : cfg.radius

    readonly property int maxRows: cfg.max_visible_rows || 9
    readonly property int rowHeight: 52
    // altura máxima da zona por baixo da pesquisa: a mesma para os resultados e para as definições
    readonly property int maxPanelHeight: maxRows * rowHeight + 16
    property bool settingsOpen: false
    // última posição conhecida do rato (coordenadas da janela); null ao abrir.
    // Serve para distinguir "o rato mexeu-se" de "a lista mudou por baixo do rato parado".
    property var lastMouse: null
    // linha escolhida (teclas/rato). Quando os resultados mudam sem se escrever nada
    // (ficheiros do Baloo, apps instaladas), a seleção fica nesta linha em vez de voltar ao topo.
    property int chosen: 0
    function select(i) {
        chosen = i
        list.currentIndex = i
        list.positionViewAtIndex(i, ListView.Contain) // teclas: a lista desliza para mostrar a escolhida
    }

    visible: false
    color: "transparent"
    title: "Searchlight"
    // janela normal (e não ferramenta) para os efeitos de abrir/fechar do KWin (Desvanecer, Escala…)
    // atuarem; o backend tira-a da barra de tarefas, do paginador e do Alt+Tab
    // sem "manter por cima": a janela fica na camada normal (ativa, por cima das outras janelas)
    // e os painéis do Plasma continuam por cima dela, sem escurecer, como estavam
    flags: Qt.FramelessWindowHint | Qt.Window

    function toggle() {
        if (visible && !closing) { dismiss(); return }
        openWith("")
    }

    // ---- efeito ao abrir e fechar. `shown` vai de 0 (invisível) a 1 (aberta) e é a opacidade da janela
    // inteira no KWin: fundo, caixa e desfoque desvanecem juntos (com a opacidade do QML o desfoque ficava
    // de fora). A Escala e o Deslizar mexem também a caixa; o desfoque segue-a a cada fotograma.
    readonly property string effect: ["none", "scale", "slide"].indexOf(cfg.animation) >= 0 ? cfg.animation : "fade"
    // a velocidade das animações do Plasma também conta (200 ms é o valor normal do longDuration);
    // com as animações desligadas no Plasma não há efeito
    readonly property real plasmaSpeed: Kirigami.Units.longDuration <= 1 ? 0 : Kirigami.Units.longDuration / 200
    readonly property int effectDuration: effect === "none" ? 0
        : Math.round(({ fast: 100, slow: 250 }[cfg.animation_speed] || 150) * plasmaSpeed)
    property real shown: 0
    property bool closing: false
    readonly property real boxScale: effect === "scale" ? 0.95 + 0.05 * shown : 1
    readonly property real boxShift: effect === "slide" ? -24 * (1 - shown) : 0
    onShownChanged: backend.setWindowOpacity(shown)
    NumberAnimation {
        id: effectAnim
        target: win
        property: "shown"
        onFinished: win.effectDone()
    }
    function animateTo(value) {
        effectAnim.stop()
        // a meio do caminho (fechar enquanto abre, ou o contrário) demora só o que falta
        const ms = Math.round(effectDuration * Math.abs(value - shown))
        if (ms <= 0) { shown = value; effectDone(); return }
        effectAnim.to = value
        effectAnim.duration = ms
        effectAnim.easing.type = value > 0 ? Easing.OutCubic : Easing.InQuad
        effectAnim.start()
    }
    function effectDone() {
        if (closing) finishClose()
        else updateBlur()
    }
    // fechar com o efeito; a janela só é escondida no fim, já invisível, e por isso o efeito
    // de fechar do KWin não se soma a este
    function dismiss() {
        if (!visible || closing) return
        closing = true
        revealFrames = 0
        revealFallback.stop()
        animateTo(0)
    }
    function finishClose() {
        effectAnim.stop()
        placeCheck.stop()
        shown = 0
        hide()
        closing = false
    }
    function activate(i) { if (!closing) backend.activate(i) }

    // abre já com texto (usado quando se escreve no ambiente de trabalho)
    function openWith(text) {
        if (closing) {
            if (active) { closing = false; if (placed) animateTo(1) }   // volta atrás a partir de onde ia
            else finishClose()                          // já perdeu o foco: abrir de novo
        }
        if (!visible) {
            shown = 0
            const s = screen
            // tamanho fixo (mínimo = máximo): o KWin maximiza as janelas do tamanho do ecrã, e uma
            // janela maximizada fica presa à área livre (abaixo do painel) até ser movida, o que fazia
            // a caixa saltar ao abrir. Uma janela de tamanho fixo não é maximizável.
            maximumWidth = s.width
            maximumHeight = s.height
            minimumWidth = s.width
            minimumHeight = s.height
            x = s.virtualX
            y = s.virtualY
            width = s.width
            height = s.height
            waitingFrame = true
            placed = false
            // invisível para o KWin até estar tudo pronto (posição, conteúdo e desfoque): sem isto
            // via-se um fotograma preto e o desfoque antes da caixa
            backend.setWindowOpacity(0)
            backend.prepareWindow()
            show()
            backend.setWindowOpacity(0)     // na 1.ª abertura a janela X só existe depois de show()
            coverTries = 0
            // pedir já o ecrã inteiro: o KWin põe a janela na área livre (abaixo do painel)
            requestCover()
            placeCheck.ticks = 0
            placeCheck.restart()
            firstFrameFallback.restart()
        }
        openedAt = Date.now()
        backend.refreshCorners()
        backend.refreshLanguage()
        settingsOpen = false
        input.text = text
        input.cursorPosition = text.length
        backend.search(text)
        win.select(0)
        lastMouse = null
        raise()
        requestActivate()
        input.forceActiveFocus()
    }

    // fechar ao perder o foco. Ao reabrir logo a seguir a fechar, o aviso de perda de foco do fecho
    // anterior pode chegar já com a janela aberta: nos primeiros instantes, confirmar antes de fechar
    property double openedAt: 0
    onActiveChanged: {
        if (active) focusCheck.stop()
        else if (Date.now() - openedAt < 400) focusCheck.restart()
        else dismiss()
    }
    Timer { id: focusCheck; interval: 250; onTriggered: if (!win.active) win.dismiss() }

    // fechar a janela (Alt+F4) só a esconde; ao sair do Searchlight deixa fechar
    property bool quitting: false

    // ---- ao abrir: pedir o desfoque logo que a janela desenha o primeiro fotograma
    property bool waitingFrame: false
    function firstFrame() {
        if (!waitingFrame) return
        waitingFrame = false
        firstFrameFallback.stop()
        backend.prepareWindow()
        coverScreen()
        updateBlur()
    }
    // o KWin põe a janela na área livre (abaixo do painel de topo); voltar a pedir o ecrã
    // inteiro, para o escurecimento chegar ao rebordo à volta de um painel flutuante
    // o KWin pode voltar a mudar a geometria depois (por exemplo com uma janela em ecrã inteiro e
    // outra janela ativa): pedir de novo, no máximo algumas vezes por abertura, para não entrar em ciclo
    property int coverTries: 0
    function coverScreen() {
        const s = screen
        if (x !== s.virtualX || y !== s.virtualY || width !== s.width || height !== s.height)
            requestCover()
    }
    function requestCover() {
        if (coverTries >= 4) return
        coverTries++
        const s = screen, d = Screen.devicePixelRatio
        backend.coverScreen(Math.round(s.virtualX * d), Math.round(s.virtualY * d),
                            Math.round(s.width * d), Math.round(s.height * d))
    }

    // o conteúdo só aparece quando a janela já está no ecrã inteiro (a posição real, perguntada
    // ao X): assim a caixa não salta enquanto o KWin a muda de sítio. Limite de 300 ms.
    property bool placed: true
    Binding { target: win.contentItem; property: "opacity"; value: win.placed ? 1 : 0 }
    Timer {
        id: placeCheck
        property int ticks: 0
        interval: 10
        repeat: true
        onTriggered: win.checkPlaced(++ticks >= 30)
    }
    function checkPlaced(force) {
        if (placed) return
        const s = screen, d = Screen.devicePixelRatio
        if (force || backend.windowCovers(Math.round(s.virtualX * d), Math.round(s.virtualY * d),
                                          Math.round(s.width * d), Math.round(s.height * d))) {
            placeCheck.stop()
            placed = true
            // o desfoque é desenhado pelo KWin logo que é pedido: pedi-lo só depois de o Qt
            // desenhar o conteúdo (agora visível), senão aparece antes do contorno da caixa
            updateBlur()
            if (closing) return
            revealFrames = 3
            revealFallback.restart()
        }
    }
    // fotogramas a esperar, com o conteúdo já visível, antes de mostrar a janela (o que o Qt desenha
    // chega ao ecrã uns fotogramas depois, via XWayland); limite de 120 ms
    property int revealFrames: 0
    function revealNow(force) {
        if (revealFrames <= 0) return
        if (!force && --revealFrames > 0) return
        revealFrames = 0
        revealFallback.stop()
        animateTo(1)
    }
    Timer { id: revealFallback; interval: 120; onTriggered: win.revealNow(true) }
    onFrameSwapped: {
        firstFrame()
        revealNow(false)
        if (effectAnim.running && (effect === "scale" || effect === "slide")) updateBlur()
    }
    onXChanged: if (visible && !waitingFrame) Qt.callLater(coverScreen)
    onYChanged: {
        if (!placed) checkPlaced(false)     // o KWin acabou de mudar a janela de sítio
        if (visible && !waitingFrame) Qt.callLater(coverScreen)
    }
    onHeightChanged: if (visible && !waitingFrame) Qt.callLater(coverScreen)
    Timer { id: firstFrameFallback; interval: 150; onTriggered: win.firstFrame() }
    onClosing: (close) => {
        if (quitting) return
        close.accepted = false
        dismiss()
    }

    Backend { id: backend }

    Connections {
        target: backend
        function onHideRequested() { win.dismiss() }
        function onSettingsRequested() { win.settingsOpen = true }
        function onToggleRequested() { win.toggle() }
        function onOpenRequested(text) { win.openWith(text) }
        function onOpenClipboardRequested() {
            clipboard.text = ""
            clipboard.paste()
            win.openWith(clipboard.text.trim())
        }
        function onCopyRequested(text) {
            clipboard.text = text
            clipboard.selectAll()
            clipboard.copy()
        }
        // Qt.exit e não Qt.quit: no Qt 6 o quit pede às janelas que fechem e é cancelado se
        // alguma recusar (e esta recusa, para só se esconder); o --quit falhava depois de a abrir
        function onQuitRequested() { win.quitting = true; Qt.exit(0) }
    }

    // área de transferência (o QML não tem acesso direto; um TextEdit escondido serve)
    TextEdit { id: clipboard; visible: false }

    // ---- desfoque do KWin por trás da caixa (pedido ao backend em píxeis do dispositivo)
    function updateBlur() {
        if (!visible || !placed) return
        const d = Screen.devicePixelRatio, k = boxScale
        // a caixa como está desenhada neste momento do efeito (a escala é feita a partir do centro)
        const cx = card.x + card.width * (1 - k) / 2
        const cy = card.y + card.height * (1 - k) / 2 + boxShift
        backend.updateBlur(Math.round(cx * d), Math.round(cy * d),
                           Math.round(card.width * k * d), Math.round(card.height * k * d),
                           Math.round(win.radius * k * d), !!cfg.blur)
    }
    onVisibleChanged: if (!visible) {
        // o desfoque fica gravado na janela: tirá-lo, para não aparecer sozinho na próxima abertura
        backend.updateBlur(0, 0, 0, 0, 0, false)
        backend.closed()
    }
    onCfgChanged: Qt.callLater(updateBlur)
    onRadiusChanged: Qt.callLater(updateBlur)

    Component.onCompleted: {
        backend.start()
        backend.refreshCorners()
        if (Qt.application.arguments.indexOf("--daemon") < 0) Qt.callLater(toggle)
    }

    // ---------------------------------------------------------------- fundo
    Rectangle {
        id: dimLayer
        anchors.fill: parent
        color: Qt.rgba(0, 0, 0, cfg.dim)
    }
    MouseArea {
        anchors.fill: parent
        onClicked: win.dismiss()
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
                color: win.alpha(win.fg, 0.15)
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
                    backend.setConfig(sl.key, JSON.stringify(Number(v.toFixed(4))))
                }
                onPressed: (m) => setFrom(m.x)
                onPositionChanged: (m) => { if (pressed) setFrom(m.x) }
            }
        }
    }

    // escolha entre várias opções (botões lado a lado)
    component SlChoice: Item {
        id: ch
        property string label
        property string key
        property var choices: []        // [[valor, texto], …]
        property string fallback: ""
        readonly property string value: win.cfg[key] !== undefined ? String(win.cfg[key]) : fallback
        width: parent.width
        height: 34

        Text {
            text: ch.label
            color: win.fg
            font.pixelSize: 14
            anchors.left: parent.left
            anchors.verticalCenter: parent.verticalCenter
        }
        Rectangle {
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            width: buttons.implicitWidth + 4
            height: 26
            radius: 13
            color: win.alpha(win.fg, win.dark ? 0.12 : 0.10)
            Row {
                id: buttons
                x: 2; y: 2
                Repeater {
                    model: ch.choices
                    Rectangle {
                        required property var modelData
                        readonly property bool on: ch.value === modelData[0]
                        width: choiceText.implicitWidth + 20
                        height: 22
                        radius: 11
                        color: on ? win.accent : "transparent"
                        Text {
                            id: choiceText
                            anchors.centerIn: parent
                            text: parent.modelData[1]
                            color: parent.on ? "white" : win.fg
                            font.pixelSize: 12
                        }
                        MouseArea {
                            anchors.fill: parent
                            onClicked: backend.setConfig(ch.key, JSON.stringify(parent.modelData[0]))
                        }
                    }
                }
            }
        }
    }

    // barra de deslocação com as cores do tema (resultados e definições)
    component SlScrollBar: QQC.ScrollBar {
        id: sb
        width: 12
        padding: 3
        background: Item {}
        contentItem: Rectangle {
            implicitWidth: 6
            radius: 3
            color: win.alpha(win.fg, sb.pressed ? 0.55 : sb.hovered ? 0.42 : 0.25)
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
            color: sw.on ? win.accent : win.alpha(win.fg, win.dark ? 0.18 : 0.15)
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
            onClicked: backend.setConfig(sw.key, JSON.stringify(!sw.on))
        }
    }

    // ---------------------------------------------------------------- caixa
    Rectangle {
        id: card
        objectName: "card"
        width: cfg.width
        // posição em relação ao ecrã, não à janela: fica no mesmo sítio mesmo que o KWin
        // dê à janela outra geometria (por exemplo abaixo do painel de topo)
        x: Math.round(win.screen.virtualX + (win.screen.width - width) / 2 - win.x)
        y: Math.round(win.screen.virtualY + win.screen.height * cfg.top - win.y)
        height: column.implicitHeight
        scale: win.boxScale
        transform: Translate { y: win.boxShift }
        radius: win.radius
        color: win.alpha(win.cardBg, cfg.opacity)
        border.width: 1
        border.color: win.alpha(win.fg, 0.10)
        onXChanged: Qt.callLater(win.updateBlur)
        onYChanged: Qt.callLater(win.updateBlur)
        onWidthChanged: Qt.callLater(win.updateBlur)
        onHeightChanged: Qt.callLater(win.updateBlur)

        // impede que cliques na caixa cheguem ao fundo (que fecha a janela)
        MouseArea { anchors.fill: parent }

        Column {
            id: column
            width: parent.width

            // ---- campo de pesquisa
            Item {
                width: parent.width
                height: 64

                Kirigami.Icon {
                    id: searchIcon
                    anchors.left: parent.left
                    anchors.leftMargin: 22
                    anchors.verticalCenter: parent.verticalCenter
                    width: 24; height: 24
                    source: "search"
                    fallback: "edit-find"
                    color: win.fg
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
                    selectedTextColor: win.accentText
                    clip: true
                    focus: true

                    Text {
                        anchors.fill: parent
                        verticalAlignment: Text.AlignVCenter
                        text: win.t("Escreve para pesquisar…", "Type to search…")
                        font: input.font
                        color: win.fgDim
                        visible: input.text.length === 0
                    }

                    onTextChanged: {
                        win.settingsOpen = false
                        backend.search(text)
                        win.select(0)
                    }

                    Keys.onPressed: (e) => {
                        if (win.closing) {
                            e.accepted = true       // a desvanecer: não escrever nem abrir nada
                        } else if (e.key === Qt.Key_Escape) {
                            if (win.settingsOpen) win.settingsOpen = false
                            else win.dismiss()
                            e.accepted = true
                        } else if (win.settingsOpen) {
                            return
                        } else if (e.key === Qt.Key_Down || e.key === Qt.Key_Tab) {
                            win.select(Math.min(list.currentIndex + 1, list.count - 1)); e.accepted = true
                        } else if (e.key === Qt.Key_Up || e.key === Qt.Key_Backtab) {
                            win.select(Math.max(list.currentIndex - 1, 0)); e.accepted = true
                        } else if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter) {
                            win.activate(list.currentIndex); e.accepted = true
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
                           ? win.hover
                           : "transparent"
                    Kirigami.Icon {
                        anchors.centerIn: parent
                        width: 20; height: 20
                        source: "configure"
                        fallback: "preferences-system"
                        color: win.fg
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
            Flickable {
                id: settingsView
                visible: win.settingsOpen
                width: parent.width
                // a mesma altura máxima da lista de resultados (menos, se o ecrã for baixo);
                // o resto vê-se com a roda do rato ou a barra
                height: Math.min(contentHeight, win.maxPanelHeight, Math.max(200, win.screen.height * (1 - cfg.top) - 65 - 24))
                contentHeight: settings.implicitHeight
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                onVisibleChanged: if (visible) contentY = 0
                QQC.ScrollBar.vertical: SlScrollBar {
                    policy: settingsView.contentHeight > settingsView.height + 1 ? QQC.ScrollBar.AlwaysOn : QQC.ScrollBar.AlwaysOff
                }
                Column {
                    id: settings
                    width: settingsView.width - 44
                    x: 22
                    topPadding: 14
                    bottomPadding: 16
                    spacing: 10

                    SlChoice {
                        label: win.t("Idioma", "Language"); key: "language"; fallback: "system"
                        choices: [["system", win.t("Sistema", "System")], ["pt", "Português"], ["en", "English"]]
                    }
                    SlSlider { label: win.t("Opacidade da caixa", "Box opacity"); key: "opacity"; from: 0.2; to: 1 }
                    SlSlider { label: win.t("Escurecer o fundo", "Dim the background"); key: "dim"; from: 0; to: 0.8 }
                    SlSlider {
                        label: win.t("Largura", "Width"); key: "width"; from: 480; to: 1100; step: 10
                        format: (v) => Math.round(v) + " px"
                    }
                    SlSlider { label: win.t("Distância ao topo", "Distance from the top"); key: "top"; from: 0.05; to: 0.5 }
                    SlSwitch {
                        label: win.t("Usar os cantos do KWin", "Use the KWin corners") + " (" + backend.kwinRadius + " px)"; key: "follow_corners"
                        visible: win.kwinCorners
                    }
                    SlSlider {
                        label: win.t("Cantos arredondados", "Rounded corners"); key: "radius"; from: 0; to: 32; step: 1
                        visible: !win.followCorners
                        format: (v) => Math.round(v) + " px"
                    }
                    SlSwitch { label: win.t("Usar as cores do tema do Plasma", "Use the Plasma theme colours"); key: "follow_theme" }
                    SlSwitch { label: win.t("Tema escuro", "Dark theme"); key: "dark"; visible: !win.follow }
                    SlSwitch { label: win.t("Desfoque por trás da caixa", "Blur behind the box"); key: "blur" }
                    SlChoice {
                        label: win.t("Efeito ao abrir e fechar", "Open and close effect"); key: "animation"; fallback: "fade"
                        choices: [["none", win.t("Nenhum", "None")], ["fade", win.t("Desvanecer", "Fade")],
                                  ["scale", win.t("Escala", "Scale")], ["slide", win.t("Deslizar", "Slide")]]
                    }
                    SlChoice {
                        label: win.t("Velocidade do efeito", "Effect speed"); key: "animation_speed"; fallback: "normal"
                        visible: win.effect !== "none"
                        choices: [["fast", win.t("Rápida", "Fast")], ["normal", "Normal"], ["slow", win.t("Lenta", "Slow")]]
                    }
                    SlSwitch { label: win.t("Pesquisar ficheiros", "Search files"); key: "file_search" }
                    SlSwitch { label: win.t("Sugerir aplicações novas", "Suggest new applications"); key: "suggest_new_apps" }
                    SlSwitch { label: win.t("Separar os resultados por tipo", "Group results by type"); key: "group_results" }
                    SlSwitch { label: win.t("Substituir o KRunner", "Replace KRunner"); key: "replace_krunner" }
                    Text {
                        width: parent.width
                        visible: !!win.cfg.replace_krunner
                        text: backend.status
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
            }

            // ---- resultados
            ListView {
                id: list
                readonly property bool grouped: win.cfg.group_results !== false
                readonly property bool scrolls: contentHeight > height - topMargin - bottomMargin + 1
                visible: !win.settingsOpen
                width: parent.width
                // cresce com os resultados até max_visible_rows linhas; a partir daí desloca-se
                height: visible && count > 0
                        ? Math.min(contentHeight + topMargin + bottomMargin, win.maxPanelHeight)
                        : 0
                topMargin: 8
                bottomMargin: 8
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                model: win.results
                currentIndex: 0
                onModelChanged: Qt.callLater(() => {
                    currentIndex = Math.max(0, Math.min(win.chosen, count - 1))
                    if (win.chosen === 0) positionViewAtBeginning()
                    else positionViewAtIndex(currentIndex, ListView.Contain)
                })

                QQC.ScrollBar.vertical: SlScrollBar {
                    id: bar
                    policy: list.scrolls ? QQC.ScrollBar.AlwaysOn : QQC.ScrollBar.AlwaysOff
                }

                delegate: Item {
                    id: row
                    required property var modelData
                    required property int index
                    readonly property bool header: list.grouped && modelData.group !== undefined
                        && (index === 0 || win.results[index - 1].group !== modelData.group)
                    readonly property bool current: ListView.isCurrentItem
                    width: list.width - (list.scrolls ? bar.width : 0)
                    height: win.rowHeight + (header ? (index === 0 ? 26 : 34) : 0)

                    // ---- cabeçalho do grupo (como no KRunner)
                    Item {
                        visible: row.header
                        width: parent.width
                        height: row.header ? row.height - win.rowHeight : 0
                        Rectangle {
                            visible: row.index > 0
                            x: 22; width: parent.width - 44
                            y: 4; height: 1
                            color: win.line
                        }
                        Text {
                            x: 22
                            anchors.bottom: parent.bottom
                            anchors.bottomMargin: 4
                            text: row.modelData.group || ""
                            color: win.fgDim
                            font.pixelSize: 11
                            font.weight: Font.DemiBold
                            font.capitalization: Font.AllUppercase
                            font.letterSpacing: 0.6
                        }
                    }

                    // ---- a linha do resultado
                    Item {
                        id: line
                        y: row.height - win.rowHeight
                        width: parent.width
                        height: win.rowHeight

                        Rectangle {
                            anchors.fill: parent
                            anchors.leftMargin: 8
                            anchors.rightMargin: 8
                            radius: 10
                            color: row.current ? win.selection : "transparent"
                        }

                        MouseArea {
                            anchors.fill: parent
                            hoverEnabled: true
                            // só segue o rato quando ele se mexe de verdade; se os resultados
                            // mudam ou deslizam por baixo do rato parado, a seleção não muda
                            onPositionChanged: (m) => {
                                const p = mapToItem(null, m.x, m.y)
                                const last = win.lastMouse
                                win.lastMouse = Qt.point(p.x, p.y)
                                if (last !== null && (last.x !== p.x || last.y !== p.y))
                                    win.select(row.index)
                            }
                            onClicked: win.activate(row.index)
                        }

                        Kirigami.Icon {
                            id: icon
                            x: 22
                            anchors.verticalCenter: parent.verticalCenter
                            width: 32; height: 32
                            source: row.modelData.icon
                            fallback: row.modelData.fallback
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
                                text: row.modelData.title
                                color: win.fg
                                font.pixelSize: row.modelData.kind === "calc" ? 20 : 15
                                font.weight: row.modelData.kind === "calc" ? Font.DemiBold : Font.Normal
                                elide: Text.ElideRight
                            }
                            Text {
                                width: parent.width
                                text: row.modelData.subtitle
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
}
