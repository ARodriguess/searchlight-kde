# Searchlight para KDE Plasma

[English](README.md) | **Português**

Versão: ver `VERSION` ou `searchlight --version`. Histórico de alterações em `CHANGELOG.pt-PT.md`.

Lançador centrado, translúcido e com desfoque, ao estilo da extensão Search Light do GNOME.
Escrito em Rust (lógica) e QML (interface), através da [CXX-Qt](https://github.com/KDAB/cxx-qt).
Por omissão usa as cores e os ícones do tema do Plasma, e muda sozinho quando trocas de tema.
Se tiveres o efeito [KDE Rounded Corners](https://github.com/matinlotfali/KDE-Rounded-Corners) ativo,
a caixa usa o mesmo raio dos cantos das janelas (o Searchlight põe-se na lista de exclusões do efeito,
para ele não desenhar cantos à volta da janela de ecrã inteiro).

A interface segue o idioma do Plasma: português, inglês, francês, alemão ou espanhol (inglês para qualquer outro).
Nas definições também se pode fixar em português ou inglês.

## Instalar
```
cd searchlight-kde
sh install.sh
```
Precisa de `rust`, `qt6-base`, `qt6-declarative` e `kirigami` (o `install.sh` instala os que faltarem).
A compilação fica em `~/.cache/searchlight-build`; a primeira demora alguns minutos.
Depois: **Definições do Sistema → Teclado → Atalhos → Adicionar novo → Comando**, comando
`~/.local/bin/searchlight`, e atribui o atalho (ex.: Super+Espaço). Se quiseres usar a tecla Super
sozinha, tira-a primeiro do Lançador de aplicações / Vista geral.

## O que pesquisa
- **Apps** — ordena por relevância e pelas que usas mais; uma app acabada de instalar aparece logo,
  e é sugerida da primeira vez que abres o Searchlight com a caixa vazia
- **Ficheiros** — através do Baloo (a partir de 3 letras)
- **Contas** — `2*(3+4)`, `sqrt(2)`, `15%4`; Enter copia o resultado
- **Comandos** — `>comando` corre-o na shell
- **Web** — última linha, abre no navegador

Os resultados aparecem separados por tipo (pode desligar-se nas definições). Quando não cabem na caixa,
aparece uma barra de deslocação e a lista desloca-se com a roda do rato.

Teclas: ↑/↓ ou Tab para escolher, Enter para abrir, Esc para fechar. Fecha também ao clicar fora da caixa.

## Escrever no ambiente de trabalho (substituir o KRunner)
Quando não há nenhuma janela em foco e escreves, o Plasma envia o texto ao KRunner por D-Bus.
Com esta opção, quem responde é o Searchlight.

1. Desligar e bloquear o KRunner (para não ficar com o serviço antes do Searchlight):
   ```
   systemctl --user list-unit-files | grep -i krunner   # confirma o nome (normalmente plasma-krunner.service)
   systemctl --user mask --now plasma-krunner.service
   pkill krunner
   ```
2. Manter ligada a opção do Plasma que envia o que se escreve no ambiente de trabalho:
   ```
   kwriteconfig6 --file krunnerrc --group General --key ActivateWhenTypingOnDesktop true
   ```
3. No Searchlight: engrenagem → **Substituir o KRunner**. O estado aparece por baixo do interruptor.
4. Em Definições → Atalhos → KRunner, tira os atalhos Alt+Espaço / Alt+F2 (ou dá-os ao Searchlight).

Para voltar ao KRunner: desliga a opção no Searchlight e corre
`systemctl --user unmask plasma-krunner.service`.

## Configurar
Carrega na **engrenagem** à direita da caixa (ou escreve "definições") para mudar o idioma, a opacidade,
o escurecimento do fundo, a largura, a posição, os cantos, o efeito ao abrir e fechar e o tema (cores do Plasma ou claro/escuro manual). Aplica na hora e fica gravado.
Esc fecha o painel de definições.

Tudo fica em `~/.config/searchlight.json`; à mão também dá (reinicia a app depois com
`searchlight --quit; searchlight --daemon &`):

| opção | o quê |
|---|---|
| `width` | largura da caixa |
| `top` | distância ao topo (0.22 = 22 % do ecrã) |
| `follow_theme` | `true` usa as cores do esquema do Plasma; `false` usa `dark` |
| `dark` | `true` escuro, `false` claro (só quando `follow_theme` está desligado) |
| `opacity` | opacidade da caixa (menos = mais vidro) |
| `dim` | quanto escurece o ecrã por trás (0 = nada, 0.8 = quase preto) |
| `max_visible_rows` | resultados visíveis de uma vez |
| `radius` | cantos arredondados (quando não segue o KWin) |
| `follow_corners` | `true` usa o raio do efeito Rounded Corners do KWin, se estiver ativo |
| `blur` | desfoque do KWin por trás |
| `animation` | efeito ao abrir e fechar: `"none"`, `"fade"`, `"scale"` ou `"slide"` |
| `animation_speed` | velocidade do efeito: `"fast"`, `"normal"` ou `"slow"` (multiplicada pela velocidade das animações do Plasma) |
| `max_results` | número máximo de apps |
| `file_search` | pesquisar ficheiros no Baloo |
| `suggest_new_apps` | sugerir as apps acabadas de instalar ao abrir |
| `group_results` | separar os resultados por tipo, com cabeçalhos |
| `web_search` | URL do motor de pesquisa (`{}` = texto) |
| `replace_krunner` | responder no lugar do KRunner (escrever no ambiente de trabalho) |
| `language` | idioma da interface: `"system"` (o do Plasma; a única forma de ter francês, alemão ou espanhol), `"pt"` ou `"en"` |

O aspeto está todo em `qml/Searchlight.qml`. Fica embutido no executável, por isso depois de
mexer é preciso voltar a correr o `install.sh`.

## Estrutura do código
- `src/main.rs` — arranque, instância única, `--quit`/`--version`
- `src/backend.rs` — objeto `Backend` usado pelo QML (pesquisa, ativar, definições, desfoque)
- `src/apps.rs` — leitura dos `.desktop` e pontuação
- `src/newapps.rs` — apps novas por sugerir (`~/.local/share/searchlight/apps.json`)
- `src/calc.rs` — calculadora (com testes: `cargo test`)
- `src/krunner.rs` — substituição do KRunner por D-Bus (zbus)
- `src/corners.rs` — raio do efeito Rounded Corners do KWin
- `src/x11.rs` — desfoque do KWin e janela fora da barra de tarefas/Alt+Tab (XWayland, x11rb)
- `src/launch.rs` — lançar apps, ficheiros e comandos
- `src/i18n.rs` — idioma da interface; as traduções estão em `i18n/*.json` (a chave é o texto em inglês)
- `qml/Searchlight.qml` — interface

## Notas
- Corre via XWayland, de propósito: é a forma de poder centrar a janela e pedir o desfoque ao KWin
  sem bibliotecas extra. As apps que lança voltam a usar Wayland normalmente.
- O desfoque precisa do efeito "Desfocar" ligado (Definições → Gestão de janelas → Efeitos).
- Os efeitos de abrir e fechar são do próprio Searchlight (ver as definições), não do KWin: a janela começa e
  acaba invisível para o KWin, para o desfoque nunca surgir antes da caixa e os efeitos não se somarem.
- Enquanto o Searchlight está aberto, o menu global da janela anterior desaparece da barra de topo
  (o Plasma mostra o menu da janela ativa); volta ao fechar.
- Se a janela abrir sem foco no teclado, baixa a "Prevenção de roubo de foco" para "Baixa" em
  Definições → Gestão de janelas → Comportamento das janelas.
- Desinstalar: `rm -r ~/.local/share/searchlight ~/.cache/searchlight-build ~/.local/bin/searchlight ~/.config/searchlight.json
  ~/.local/share/applications/searchlight.desktop ~/.config/autostart/searchlight.desktop`
