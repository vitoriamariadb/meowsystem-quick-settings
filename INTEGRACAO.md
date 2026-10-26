# Integração com o MeowSystem

O que o MeowSystem precisa saber para compilar, instalar, configurar e vestir o
**Ajustes rápidos**, e o que falta do lado dele para uma seção «Extensões».

| | |
| --- | --- |
| repositório | `https://github.com/vitoriamariadb/meowsystem-quick-settings` (ramo `main`) |
| upstream | `https://github.com/DrakRosmann/cosmic-ext-applet-quick-settings` |
| app id | `io.github.meowsystem.AjustesRapidos` |
| binário | `meowsystem-quick-settings` |
| nome no painel | «Ajustes rápidos» (pt-BR; inglês e francês conforme o idioma) |
| licença | GPL-3.0, a do upstream |

## Compilar

Rust 1.93 ou mais novo; as bibliotecas de sistema são as do `deps.sh` (no Pop!_OS:
`build-essential`, `pkgconf`, `libxkbcommon-dev`, `libwayland-dev`; em tempo de execução
`wireplumber`, `pipewire-bin`, `pulseaudio-utils`, `curl`).
O libcosmic vem pinado no `Cargo.lock` (`d4d71fd53e5ed6bd3a430089114dffa2da3cd498`); com
`--locked` a compilação de amanhã é a de hoje.

```sh
cargo build --release --locked
cargo test --locked
```

O `install.sh` chama o `deps.sh`, que pode rodar `sudo apt`. Uma receita do MeowSystem não
deve usá-lo: compila com `cargo` e copia os três arquivos abaixo.

## Instalar (em `~/.local`, sem root)

| arquivo | destino |
| --- | --- |
| `target/release/meowsystem-quick-settings` | `~/.local/bin/meowsystem-quick-settings` |
| `data/io.github.meowsystem.AjustesRapidos.desktop.in`, com `@bindir@` trocado por `~/.local/bin` (caminho absoluto) | `~/.local/share/applications/io.github.meowsystem.AjustesRapidos.desktop` |
| `data/icons/scalable/apps/io.github.meowsystem.AjustesRapidos.svg` | `~/.local/share/icons/hicolor/scalable/apps/io.github.meowsystem.AjustesRapidos.svg` |

O `.desktop` tem `X-CosmicApplet=true` e `X-NotificationsApplet=true`: o painel o lista
entre os applets e lhe dá o socket das notificações. O painel só lê a lista de applets ao
subir: depois de instalar, o applet aparece em Configurações › Área de trabalho › Painel ›
Applets; um applet já posto no painel só troca de binário quando o `cosmic-panel` reinicia.

Desfazer: apagar os três arquivos. A configuração própria fica em
`~/.config/cosmic/io.github.meowsystem.AjustesRapidos/v1/`.

## Configuração (cosmic-config, versão 1)

Cada chave é um arquivo RON em `~/.config/cosmic/io.github.meowsystem.AjustesRapidos/v1/<chave>`.
Uma chave que não existe ali é lida, só lida, de
`~/.config/cosmic/io.github.DrakRosmann.CosmicExtAppletQuickSettings/v1/<chave>` (o flatpak do
upstream); a primeira escolha feita na interface já grava no id novo. Por isso **migrar do
flatpak não pede cópia**: basta trocar o applet no painel, e os blocos, a ordem e as escolhas
vêm junto. Quem quiser o id novo independente do antigo copia os arquivos uma vez.

| chave | tipo | padrão | o que faz |
| --- | --- | --- | --- |
| `tiles` | lista de texto | `["wifi", "bluetooth", "power", "do-not-disturb", "dark-mode", "airplane"]` | os blocos, na ordem; `"<id>:small"` é o bloco pequeno |
| `hide_active_tiles` | bool | `false` | esconde da barra os ícones dos blocos ligados (do upstream; verdadeiro esconde) |
| `bar_hidden_tiles` | lista de texto | `[]` | ids dos blocos que, ligados, não põem o ícone na barra |
| `show_privacy` | bool | `true` | câmera e microfone em uso, na barra |
| `show_notifications` | bool | `true` | o balão de notificações novas, na barra |
| `show_network` | bool | `true` | o ícone de rede, na barra |
| `show_volume` | bool | `true` | o ícone de volume, na barra |
| `show_peripherals` | bool | `true` | a bateria de cada periférico, na barra |
| `show_battery` | bool | `true` | a bateria do computador, na barra |
| `show_battery_percentage` | bool | `false` | a porcentagem ao lado da bateria (do upstream) |
| `show_sliders` | bool | `true` | os sliders de brilho e volume, no popup |
| `show_media` | bool | `true` | o cartão do que está tocando, no popup |
| `show_notification_list` | bool | `true` | o painel de notificações, no popup |
| `bar_spacing` | texto | `"small"` | espaço entre os ícones da barra: `small`, `medium`, `large` |
| `do_not_disturb_until` | inteiro | `0` | fim do Não perturbe temporário, em segundos Unix; `0` é sem prazo |

Ids dos blocos: `wifi`, `vpn`, `bluetooth`, `power`, `do-not-disturb`, `dark-mode`,
`airplane`, `microphone`, `keep-awake`, `tiling`, `magnifier`, `invert-colors`,
`screen-reader`, `high-contrast`, `screenshot`, `workspaces`, `touchpad`, `hot-edge`.

Não perturbe e Tema escuro não são chaves daqui: são as do próprio COSMIC
(`com.system76.CosmicNotifications` e `com.system76.CosmicTheme.Mode`).

A configuração ao vivo de hoje (flatpak do upstream, painel «Panel») tem
`hide_active_tiles = true`, `show_battery_percentage = true` e
`tiles = [wifi, bluetooth, power, dark-mode, airplane, tiling, screenshot, microphone, magnifier]`:
é isso que o fork lê na primeira subida.

## Contrato do tema

Sem nada, cores e ícones são os do tema do COSMIC (o do painel, claro ou escuro). Um theme
pack põe por cima um arquivo de texto:

- caminho: `$XDG_CONFIG_HOME/meowsystem/extensoes/io.github.meowsystem.AjustesRapidos/tema.conf`
  (`~/.config/…` sem `XDG_CONFIG_HOME`); a variável `MEOWSYSTEM_TEMA`, com um caminho, manda
  mais que ele;
- formato: `chave = valor`, um por linha; `#` no começo da linha é comentário; espaços em
  volta não contam;
- cores: só `#rrggbb` ou `#rrggbbaa`. Nome de paleta (`mauve`) não vale: quem traduz a
  paleta do pack em hex é o MeowSystem;
- ícones: `icone.<id-do-bloco> = <nome de ícone do tema>` ou o caminho absoluto de um `.svg`
  ou `.png`; o ícone vale para o bloco em todos os estados dele (no popup, na edição e na
  barra);
- erro: arquivo que falta é o tema do COSMIC; chave desconhecida, cor inválida, id de bloco
  que não existe ou nome de ícone com caractere estranho são pulados com um `WARN` no log, e
  o resto do arquivo vale. Nada disso derruba o applet;
- releitura: na subida e cada vez que o popup abre. Se o arquivo some, volta o tema do
  COSMIC; quando o tema do sistema muda, as cores do arquivo são reaplicadas sobre o novo.

| chave | pinta |
| --- | --- |
| `acento` | blocos ligados, sliders, escolhas marcadas, contador de notificações (hover e foco derivados como o COSMIC faz) |
| `destaque` | texto e ícones sobre o acento, dentro de um bloco ligado |
| `fundo` | fundo dos painéis do popup |
| `borda` | contorno e divisórias dos painéis |
| `texto` | texto e ícones dos painéis (e da barra, quando não há `tinta`) |
| `bloco` | fundo dos blocos desligados, dos botões redondos e dos cartões; hover e pressionado puxam para `texto` |
| `tinta` | ícones simbólicos da barra do painel |
| `camera` | indicador de câmera em uso (extra) |
| `microfone` | indicador de microfone em uso (extra) |

Exemplo (Catppuccin Mocha, mauve):

```ini
acento = #cba6f7
destaque = #1e1e2e
fundo = #1e1e2e
borda = #45475a
texto = #cdd6f4
bloco = #313244
tinta = #cdd6f4
camera = #a6e3a1
microfone = #fab387
icone.dark-mode = weather-clear-night-symbolic
```

A página de ajustes, na seção «Tema», diz de onde vem o tema e quantas linhas foram puladas.

## O que falta do lado do MeowSystem («Extensões»)

1. **Receita de build** no molde de `scripts/midia_build.sh`: um `src/applets/quick-settings/PINO`
   com `URL` (o repositório acima), `COMMIT` (um commit do `main`) e `LIBCOSMIC`
   (`d4d71fd53e5ed6bd3a430089114dffa2da3cd498`, só documental: quem garante é o
   `Cargo.lock` com `--locked`); clone em `~/.local/state/meowsystem/…`, `cargo build
   --release --locked`, carimbo com o sha256 do binário e o `rustc -V`, `--conferir` que só
   lê, e compilar só com uma variável explícita, como o `MIDIA_COMPILAR=1`. A regra do
   `applet_pino.sh` (seguir o libcosmic do painel instalado) vale igual.
2. **Instalar** os três arquivos da tabela de cima, sem `install.sh` nem `deps.sh`.
3. **Trocar no painel** o flatpak `io.github.DrakRosmann.CosmicExtAppletQuickSettings` pelo
   `io.github.meowsystem.AjustesRapidos`, na mesma posição do painel «Panel», e reiniciar o
   `cosmic-panel`: é a ordem de quem usa, então é decisão dela, não do doctor. A configuração
   vem sozinha (seção de cima). O flatpak pode ficar instalado.
4. **Vestir**: o pack escreve o `tema.conf` a partir da paleta (as nove chaves acima, em hex);
   o applet relê ao abrir o popup, sem reiniciar o painel.
5. **Doctor**: conferir binário e carimbo, o `.desktop` com o `Exec` absoluto, e o `tema.conf`
   igual ao que o pack gera.
