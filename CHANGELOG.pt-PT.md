# Changelog

[English](CHANGELOG.md) | **Português**

Versões no formato MAJOR.MINOR.PATCH:
- **MINOR** sobe quando há funcionalidades novas;
- **PATCH** sobe com correções;
- **MAJOR** sobe com mudanças grandes (a 1.0.0 é a reescrita em Rust).

## [1.6.1] — 2026-12-19
### Alterado
- A opção de idioma passa a ter só **Sistema** e **English**. O português funciona como o francês, o alemão e o
  espanhol: é usado quando o Plasma está em português. Quem tinha o português escolhido passa para **Sistema**.

## [1.6.0] — 2026-12-19
### Adicionado
- Interface em francês, alemão e espanhol. São usados quando o idioma está em **Sistema** e o Plasma está num
  deles; com qualquer outro idioma do sistema a interface fica em inglês. O português e o inglês continuam
  a poder ser escolhidos nas definições.
- Escrever "paramètres", "Einstellungen" ou "ajustes" também encontra as definições quando a interface está nesse idioma.

## [1.5.0] — 2026-12-19
### Adicionado
- Efeitos ao abrir e fechar, à escolha nas definições: **Nenhum**, **Desvanecer** (por omissão), **Escala** e
  **Deslizar**, com três velocidades (rápida, normal, lenta). O fundo, a caixa e o desfoque acompanham-se.
  A velocidade das animações do Plasma também conta: com as animações desligadas no Plasma não há efeito.
- O painel de definições passa a ter no máximo a altura da lista de resultados e desloca-se (roda do rato ou barra).
### Alterado
- O Searchlight desenha o seu próprio efeito de fecho, por isso o do KWin deixa de se ver nele.
- Ao reabrir logo a seguir a fechar, um aviso atrasado de perda de foco já não fecha logo a janela.

## [1.4.4] — 2026-12-18
### Corrigido
- Com uma janela aberta, ao abrir ainda aparecia um fotograma preto e depois o desfoque sozinho, antes da
  caixa e do fundo escurecido. A janela passa a começar totalmente transparente para o KWin
  (`_NET_WM_WINDOW_OPACITY` 0) enquanto é posta no sítio e desenhada, e só fica opaca quando o conteúdo
  já está no ecrã: fundo, caixa e desfoque aparecem juntos.
### Alterado
- O efeito de abertura do KWin (Desvanecer, Escala…) deixa de se ver, porque a janela começa invisível;
  o efeito de fecho continua a funcionar.

## [1.4.3] — 2026-12-18
### Corrigido
- Com o efeito Rounded Corners do KWin ativo, apareciam cantos arredondados e um contorno à volta do ecrã
  inteiro (desde a 1.4.2 a janela é normal, e o efeito arredonda-a). O Searchlight passa a pôr-se na lista
  de exclusões do efeito (`[Round-Corners] Exclusions` no `kwinrc`) e recarrega o efeito; a caixa mantém
  os mesmos cantos de antes.
- O desfoque voltava a aparecer antes do contorno da caixa: agora é pedido dois fotogramas depois de o
  conteúdo ficar visível.

## [1.4.2] — 2026-12-18
### Corrigido
- A caixa ainda saltava ao abrir com uma janela maximizada e outra mais pequena ativa, às vezes com um
  fotograma preto: o KWin punha primeiro a janela na área livre abaixo do painel de topo (e, por ter o tamanho
  do ecrã, maximizava-a), e só depois a passava para o ecrã inteiro. Agora a janela tem tamanho fixo (não pode
  ser maximizada), pede o ecrã inteiro logo a seguir a aparecer, e o conteúdo só se mostra quando a janela já
  cobre mesmo o ecrã (no máximo 300 ms depois).
- O desfoque deixa de ficar gravado na janela escondida entre aberturas.
### Alterado
- A janela passa a ser uma janela normal em vez de um diálogo (os efeitos de abrir/fechar do KWin continuam a atuar).

## [1.4.1] — 2026-12-18
### Corrigido
- A caixa descia quando havia uma janela em ecrã inteiro e outra janela mais pequena ativa: o KWin deixava
  então a janela do Searchlight abaixo do painel de topo. A caixa passa a ser posicionada em relação ao ecrã
  (fica no mesmo sítio seja qual for a geometria da janela), e o Searchlight volta a pedir o ecrã inteiro
  se o KWin mudar a geometria da janela depois de ela aparecer.

## [1.4.0] — 2026-12-18
### Adicionado
- Interface em inglês. Opção nova "Idioma" nas definições: "Sistema" (por omissão) segue o idioma do
  Plasma, ou escolhe-se Português ou English. Qualquer idioma que não seja o português mostra o inglês.
  O idioma do Plasma é visto de novo sempre que o Searchlight abre, por isso mudá-lo não obriga a reiniciar.
- Em inglês, os resultados da calculadora usam ponto decimal (ao escrever continua a aceitar vírgula).

## [1.3.1] — 2026-12-18
### Corrigido
- O ecrã escurecido não chegava ao topo: o KWin punha a janela abaixo do painel de topo, e a faixa à volta
  de um painel flutuante ficava por escurecer. Agora a janela volta a ocupar o ecrã inteiro depois de aparecer.
- Os painéis do Plasma ficam por cima do escurecimento, tal como estavam antes de abrir o Searchlight
  (a janela deixou de pedir "manter por cima de todas").

## [1.3.0] — 2026-12-18
### Alterado
- A janela passa a ser do tipo "diálogo": os efeitos de abrir e fechar janelas do KWin (Desvanecer, Escala,
  Deslizar…) passam a atuar no Searchlight. Escolhe-se o efeito em Definições do sistema → Gestão de
  janelas → Efeitos.
### Corrigido
- Um painel flutuante deixava de flutuar ao abrir o Searchlight (como com uma janela maximizada): a janela
  não estava marcada para ficar fora da barra de tarefas, e o painel contava-a como uma janela que lhe toca.
  Agora fica fora da barra de tarefas, do paginador e do Alt+Tab.
### Limitação conhecida
- O menu global (por exemplo, o do Dolphin na barra de topo) desaparece enquanto o Searchlight está aberto:
  o Plasma mostra o menu da janela ativa, e o Searchlight tem de estar ativo para receber o teclado.

## [1.2.2] — 2026-12-18
### Corrigido
- Ao abrir, o desfoque aparecia antes da caixa e do fundo escurecido: o desfoque é desenhado pelo KWin e não
  acompanha animações do QML. A animação de entrada saiu; fundo, caixa e desfoque aparecem no mesmo fotograma
  (com o efeito "Desvanecer" do KWin ligado, é ele que faz a transição da janela inteira).

## [1.2.1] — 2026-12-18
### Corrigido
- Ao abrir, o fundo escurecido às vezes aparecia depois da caixa: só o fundo tinha animação, e ela começava
  antes de a janela estar no ecrã. Agora o fundo e a caixa aparecem juntos (120 ms), a partir do primeiro
  fotograma desenhado, e o desfoque é pedido no mesmo instante.

## [1.2.0] — 2026-12-18
### Adicionado
- Barra de deslocação vertical quando há mais resultados do que cabem na caixa; a lista desloca-se com a
  roda do rato e acompanha as setas do teclado.
- Resultados separados por tipo, como no KRunner: cabeçalhos "Aplicações", "Ficheiros", "Calculadora",
  "Pesquisa na web"… Opção "Separar os resultados por tipo" (`group_results`), ligada por omissão.
### Corrigido
- `searchlight --quit` não fechava o Searchlight depois de a janela ter sido aberta (no Qt 6 o pedido de
  saída era cancelado porque a janela recusa fechar, para se esconder). O `install.sh` disfarçava isto.

## [1.1.1] — 2026-12-18
### Corrigido
- A seleção saltava para o início e não acompanhava o rato: a vigilância das pastas de aplicações (1.1.0)
  reagia também às leituras dos `.desktop`, e cada releitura da lista gerava novas leituras. A lista de
  resultados estava sempre a ser refeita (a última linha alternava entre um ficheiro e a pesquisa na web)
  e o Searchlight gastava CPU sem parar. Agora só contam ficheiros `.desktop` criados, apagados,
  renomeados ou escritos, e os resultados só são refeitos se a lista de apps mudou mesmo.
- Quando os resultados mudam sem se escrever nada (ficheiros do Baloo a chegar, apps instaladas), a
  seleção fica na linha onde estava em vez de voltar ao topo.

## [1.1.0] — 2026-12-18
### Adicionado
- As apps aparecem no Searchlight logo depois de instaladas (e desaparecem logo depois de removidas):
  as pastas de aplicações são vigiadas e a lista é relida assim que a instalação termina, em vez de
  esperar até 5 minutos.
- Sugestão de apps novas: ao abrir o Searchlight pela primeira vez depois de instalar uma app, ela aparece
  como sugestão ("Nova aplicação") com a caixa vazia. Funciona também com apps instaladas com o
  Searchlight desligado. Opção "Sugerir aplicações novas" (`suggest_new_apps`), ligada por omissão.

## [1.0.0] — 2026-12-18
### Alterado
- Reescrito em Rust (CXX-Qt + QML) em vez de Python/PySide6: arranque mais rápido (sem os ~230 ms
  de carregar o PySide6) e um único executável com a interface embutida.
- A pesquisa de ficheiros no Baloo corre numa thread à parte, por isso a escrita nunca encrava.
- Os ícones passam a vir do Kirigami (ícones do tema; os monocromáticos seguem a cor do texto).
### Adicionado
- Cores do tema do Plasma: a caixa, o texto e o destaque seguem o esquema de cores do sistema e
  mudam na hora quando se troca de tema. Opção "Usar as cores do tema do Plasma" (`follow_theme`),
  ligada por omissão; desligada, volta o modo claro/escuro manual.
- Cantos do KWin: se o efeito Rounded Corners (`kwin4_effect_shapecorners`) estiver ativo, a caixa e o
  desfoque usam o mesmo raio das janelas (`[Round-Corners] Size` no `kwinrc`). Opção "Usar os cantos do
  KWin" (`follow_corners`), ligada por omissão; volta a ler o raio sempre que o Searchlight abre.
- Ícones de ficheiros pelo tipo (PDF, documentos, pastas…).
### Removido
- `searchlight.py` e a dependência do PySide6.

## [0.4.2] — 2026-12-05
### Corrigido
- Ao abrir com o rato parado sobre a zona dos resultados, a opção por baixo do rato ficava
  selecionada em vez da primeira. Agora o rato só muda a seleção quando se mexe.

## [0.4.1] — 2026-11-04
### Corrigido
- Escrever no ambiente de trabalho não abria o Searchlight no Plasma 6.8: o Plasma passou a enviar o
  texto por `org.freedesktop.Application.ActivateAction("Query", …)` em `/org/kde/krunner`,
  que agora também é respondido.

## [0.4.0] — 2026-11-04
### Adicionado
- Opção "Substituir o KRunner": o Searchlight fica com o serviço D-Bus `org.kde.krunner`,
  por isso escrever no ambiente de trabalho (sem janelas em foco) abre o Searchlight já com o texto.
- Estado da substituição visível no painel de definições.

## [0.3.1] — 2026-11-03
### Corrigido
- Atualizar deixava a versão antiga a correr: o `install.sh` agora reinicia o Searchlight sozinho.
### Adicionado
- `searchlight --quit` para fechar a instância que está a correr.

## [0.3.0] — 2026-11-03
### Adicionado
- Painel de definições (engrenagem na caixa, ou escrever "definições"): opacidade, escurecer o fundo,
  largura, distância ao topo, cantos, tema escuro, desfoque e pesquisa de ficheiros. Aplica na hora.
- Fundo escurecido por trás da caixa (opção `dim`), com animação ao abrir.
- Clicar fora da caixa fecha o Searchlight.
- Versão visível no painel de definições e em `searchlight --version`.
### Alterado
- A janela cobre o ecrã; o desfoque fica só atrás da caixa.
- Ícones com alternativas, para funcionar com temas Adwaita e Breeze.

## [0.2.0] — 2026-11-03
### Corrigido
- A janela já não salta para cima e para baixo enquanto se escreve (altura fixa).
### Adicionado
- Opção `max_visible_rows`.

## [0.1.0] — 2026-11-02
### Adicionado
- Primeira versão: caixa centrada e translúcida com desfoque do KWin.
- Pesquisa de apps (ordenadas pelo uso), ficheiros (Baloo), calculadora, `>comando` e pesquisa na web.
- Instância única com alternar por atalho; arranque automático com a sessão do Plasma.
