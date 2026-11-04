# Searchlight para KDE Plasma

Versão: ver `VERSION` ou `searchlight --version`. Histórico de alterações em `CHANGELOG.md`.

Lançador centrado, translúcido e com desfoque, ao estilo da extensão Search Light do GNOME.

## Instalar
```
cd searchlight-kde
sh install.sh
```
Depois: **Definições do Sistema → Teclado → Atalhos → Adicionar novo → Comando**, comando
`~/.local/bin/searchlight`, e atribui o atalho (ex.: Super+Espaço). Se quiseres usar a tecla Super
sozinha, tira-a primeiro do Lançador de aplicações / Vista geral.

## O que pesquisa
- **Apps** — ordena por relevância e pelas que usas mais
- **Ficheiros** — através do Baloo (a partir de 3 letras)
- **Contas** — `2*(3+4)`, `sqrt(2)`, `15%4`; Enter copia o resultado
- **Comandos** — `>comando` corre-o na shell
- **Web** — última linha, abre no navegador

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
Carrega na **engrenagem** à direita da caixa (ou escreve "definições") para mudar a opacidade,
o escurecimento do fundo, a largura, a posição, os cantos e o tema. Aplica na hora e fica gravado.
Esc fecha o painel de definições.

Tudo fica em `~/.config/searchlight.json`; à mão também dá (reinicia a app depois com
`searchlight --quit; searchlight --daemon &`):

| opção | o quê |
|---|---|
| `width` | largura da caixa |
| `top` | distância ao topo (0.22 = 22 % do ecrã) |
| `dark` | `true` escuro, `false` claro |
| `opacity` | opacidade da caixa (menos = mais vidro) |
| `dim` | quanto escurece o ecrã por trás (0 = nada, 0.8 = quase preto) |
| `max_visible_rows` | resultados visíveis de uma vez |
| `radius` | cantos arredondados |
| `blur` | desfoque do KWin por trás |
| `max_results` | número máximo de apps |
| `file_search` | pesquisar ficheiros no Baloo |
| `web_search` | URL do motor de pesquisa (`{}` = texto) |
| `replace_krunner` | responder no lugar do KRunner (escrever no ambiente de trabalho) |

O aspeto está todo em `~/.local/share/searchlight/app/Searchlight.qml`, se quiseres mexer.

## Notas
- Corre via XWayland, de propósito: é a forma de poder centrar a janela e pedir o desfoque ao KWin
  sem bibliotecas extra. As apps que lança voltam a usar Wayland normalmente.
- O desfoque precisa do efeito "Desfocar" ligado (Definições → Gestão de janelas → Efeitos).
- Se a janela abrir sem foco no teclado, baixa a "Prevenção de roubo de foco" para "Baixa" em
  Definições → Gestão de janelas → Comportamento das janelas.
- Desinstalar: `rm -r ~/.local/share/searchlight ~/.local/bin/searchlight ~/.config/searchlight.json
  ~/.local/share/applications/searchlight.desktop ~/.config/autostart/searchlight.desktop`
