# Rice — Hyprland 0.57 + Quickshell + matugen

[![Arch Linux](https://img.shields.io/badge/Arch%20Linux-1793d1?logo=archlinux&logoColor=white)](https://archlinux.org)
[![Hyprland](https://img.shields.io/badge/Hyprland-0.57-58e1ff)](https://hypr.land)
[![Rust](https://img.shields.io/badge/Rust-eframe%20%2F%20egui%200.38-b7410e?logo=rust&logoColor=white)](rice-settings/)
[![License](https://img.shields.io/badge/licen%C3%A7a-MIT-green)](LICENSE)

Rice completo para **Arch Linux** com **Hyprland 0.57** (configuração em Lua),
**Quickshell 0.3** e tema dinâmico **Material You** gerado pelo **matugen 4** a
partir do wallpaper. Inclui dois aplicativos em Rust — **Rice Settings** e
**Rice Wallpapers** — para trocar tema, wallpaper, barra/Config.js, Hyprland,
**atalhos de teclado** e **baixar wallpapers da internet** (Wallhaven e Openverse).

Tudo é instalado por um único script: [`install.sh`](install.sh).

![Início do Rice Settings](assets/screenshots/home.png)

## Destaques

- **Tema em tempo real** — wallpaper + modo (`dark`/`light`) + esquema de cores
  (10 esquemas Material You) via `~/.local/bin/rice/theme` (matugen), aplicado em
  Hyprland, Quickshell, kitty, waybar, wofi, btop, fastfetch, Starship, fzf,
  hyprlock, GTK 3/4 e Qt (qt6ct).
- **Quickshell** (`qs -c rice`) — barra superior flutuante com blur (efeito de
  vidro), workspaces, janela ativa, mídia (MPRIS), relógio, bandeja, rede,
  Bluetooth, volume, CPU/RAM, notificações (toasts + central), launcher fuzzy
  com ícones e dicas de teclado, histórico de clipboard, OSD de volume e menu de
  energia.
- **Terminal e shell** — **fastfetch** personalizado (logo Arch + informações do
  sistema nas cores do tema), prompt **Starship**, aliases modernos (`eza`,
  `bat`, `zoxide`, `fzf`, `fd`), **btop** com tema do matugen e **kitty**
  ajustado (abas powerline, cursor beam, transparência). Tudo carregado pelo
  `~/.bashrc` via `~/.config/rice/shell.sh`.
- **Alternativas waybar/wofi** — configs completas e tematizadas de **waybar**
  (ilhas de vidro, workspaces, janela ativa, relógio, bandeja, rede, Bluetooth,
  volume, CPU/RAM e energia) e **wofi** (busca fuzzy com ícones) para quem
  preferir trocar a barra/launcher do Quickshell; já instaladas e prontas.
- **Blur dos painéis** — regras `hl.layer_rule()` em `rules.lua` dão efeito de
  vidro à barra, launcher, clipboard, menu de energia, notificações e OSD do
  Quickshell (respeitando o perfil de performance: sem blur em `max`).
- **Rice Settings** (`rice-settings`) — gerenciador completo: Início, Aparência,
  Wallpaper, **Atalhos**, Barra & Shell, Hyprland (incluindo **resolução dos
  monitores**) e Sistema.
- **Rice Wallpapers** (`rice-wallpaper`) — app dedicado de wallpapers (locais e
  online), abre direto na página Wallpaper.
- **Wallpapers online** — aba **Baixar da internet**: busca por termo no
  **Wallhaven** e no **Openverse**, filtros de ordenação/resolução, paginação,
  miniaturas em cache, botões **Baixar** e **Baixar e aplicar**.
- **Atalhos de teclado** — página **Atalhos**: lista os binds de
  `~/.config/hypr/config/binds.lua`, permite alterar a combinação (capturando as
  teclas ou digitando), adicionar e remover atalhos com validação (`luac -p`) e
  reload do Hyprland (`hyprctl reload` + `hyprctl configerrors`).
- **Resolução dos monitores** — na página **Hyprland**: lista os monitores
  ativos via `hyprctl monitors -j`, mostra a resolução em uso e permite escolher
  a resolução e a taxa de atualização (modos disponíveis do monitor,
  `preferred`, `highres` ou `highrr`). A escolha é gravada em
  `~/.config/hypr/config/monitors.lua` (preservando comentários e outras
  regras), validada com `luac -p` e aplicada na hora com `hyprctl reload`.
- **Hyprland em Lua** — configuração modular em `~/.config/hypr/config/*.lua`
  (tema, monitores, ambiente, geral, binds, regras, autostart, programas).
- **Instalador automático** — instala dependências pelo `pacman`, faz backup das
  configurações atuais, instala configs/scripts, compila os apps Rust (ou baixa
  binários prontos) e gera o tema inicial.

## Capturas de tela

| | |
|---|---|
| **Início** — visão geral, paleta e serviços | **Aparência** — modo, esquemas e paleta |
| ![Início](assets/screenshots/home.png) | ![Aparência](assets/screenshots/appearance.png) |
| **Wallpapers** — aba Meus wallpapers | **Wallpapers online** — busca no Wallhaven |
| ![Wallpapers](assets/screenshots/wallpapers.png) | ![Wallpapers online](assets/screenshots/wallpapers-online.png) |
| **Atalhos** — edição de `binds.lua` | **Hyprland** — resolução dos monitores, perfis e geometria |
| ![Atalhos](assets/screenshots/shortcuts.png) | ![Hyprland](assets/screenshots/hyprland.png) |
| **Barra & Shell** — edição de `Config.js` | |
| ![Barra & Shell](assets/screenshots/shell.png) | |

## Instalação

### Opção 1 — direto do GitHub (um comando)

```bash
bash <(curl -fsSL https://raw.githubusercontent.com/VulgoM3/rice/main/install.sh)
```

O script baixa o repositório em um diretório temporário, instala tudo e remove
o temporário ao final.

### Opção 2 — clonando o repositório

```bash
git clone https://github.com/VulgoM3/rice.git
cd rice
./install.sh
```

### O que o instalador faz

1. **Dependências** — no Arch Linux, verifica os pacotes necessários e instala
   os ausentes com `sudo pacman -S --needed` (Hyprland, hyprpaper, hypridle,
   hyprlock, hyprpolkitagent, hyprpicker, xdg-desktop-portal-hyprland,
   Quickshell, matugen, kitty, fastfetch, btop, starship, eza, zoxide, bat, fzf,
   fd, waybar, wofi, dolphin, qt6ct, temas GTK/ícones/cursores, fontes Inter e
   JetBrainsMono Nerd Font, cliphist, wl-clipboard, grim, slurp, swappy,
   brightnessctl, playerctl, PipeWire/WirePlumber, polkit, NetworkManager, BlueZ,
   python, curl, lua, uwsm). Para compilar do código, instala também `rust` e
   `base-devel` se faltarem.
2. **Backup** — salva as configurações atuais em
   `~/.local/state/rice/backups/pre-install-<data>.tar.gz` antes de sobrescrever.
3. **Configurações** — instala `hypr/`, `quickshell/rice/`, `matugen/`, `kitty/`,
   `gtk-3.0/`, `gtk-4.0/`, `qt6ct/`, `fastfetch/`, `btop/`, `waybar/`, `wofi/`,
   `rice/` e `starship.toml` em `~/.config/`, substituindo o placeholder
   `__HOME__` pelo seu `$HOME` real.
4. **Scripts** — instala `theme`, `launcher`, `clipboard`, `notifications`,
   `powermenu` e `screenshot` em `~/.local/bin/rice/`, garante `~/.local/bin` no
   `PATH` do bash/zsh e adiciona o bloco `# >>> rice: shell >>>` no `~/.bashrc`
   (carrega `~/.config/rice/shell.sh`: fastfetch, Starship, aliases, zoxide e
   fzf).
5. **Wallpaper padrão** — copia `assets/wallpaper.png` para
   `~/Pictures/wallpaper.png` somente se ainda não existir um wallpaper ali.
6. **Apps Rust** — compila `rice-settings` e `rice-wallpaper` (release) com
   Cargo e instala binários, ícones e arquivos `.desktop`. Se a compilação
   falhar (ou `cargo` não existir), baixa os binários prontos da release
   `v0.2.0` do GitHub.
7. **Tema inicial** — roda `~/.local/bin/rice/theme ~/Pictures/wallpaper.png
   dark scheme-vibrant` para gerar a paleta Material You e os temas dos apps.
8. Se estiver dentro de uma sessão Hyprland, recarrega o compositor e o shell.

### Opções do instalador

| Opção | Descrição |
|---|---|
| `--no-deps` | Não instala pacotes do sistema (útil se você já tem tudo ou não tem sudo). |
| `--prebuilt` | Baixa os binários prontos (`rice-settings`, `rice-wallpaper`) da release em vez de compilar. |
| `--skip-build` | Não compila nem baixa os apps; mantém os binários já instalados (reinstala só configs/scripts/tema). |
| `--no-backup` | Não cria o backup das configurações atuais. |
| `-h`, `--help` | Mostra a ajuda. |

Exemplos:

```bash
./install.sh --no-deps              # sem mexer em pacotes do sistema
./install.sh --prebuilt             # sem compilar Rust
./install.sh --skip-build --no-deps # só configurações e scripts
```

### Depois de instalar

- Se o Hyprland já estava rodando, saia e entre de novo na sessão (ou rode
  `hyprctl reload && qs -c rice ipc call theme reload`). Em sessões com greetd +
  tuigreet, escolha a sessão **Hyprland** no login.
- **Ajuste o monitor** em `~/.config/hypr/config/monitors.lua` (ou pela página
  **Hyprland** do Rice Settings, que lista as resoluções suportadas e aplica na
  hora) — o repositório mantém o modo original do rice (`1920x1080@74.97`); use
  `mode = "preferred"` para o modo nativo do seu monitor.
- `~/.config/hypr/config/env.lua` define `LIBVA_DRIVER_NAME="radeonsi"` (AMD RX
  580 do setup original); remova/ajuste se usar outra GPU.
- Teste o tema:

  ```bash
  ~/.local/bin/rice/theme ~/Pictures/wallpaper.png dark scheme-vibrant
  ~/.local/bin/rice/theme toggle
  ~/.local/bin/rice/theme status
  ```

  Todos os apps (Quickshell, kitty, waybar, wofi, btop, fastfetch, Starship,
  fzf, GTK, Qt) leem os arquivos gerados pelo matugen — ao trocar o tema pelo
  app ou pelo comando acima, eles acompanham a nova paleta (o `theme` também
  recarrega o waybar se estiver rodando).

- Abra um **terminal novo** para ver o fastfetch, o prompt Starship e os
  aliases. Para pular o fastfetch automático naquele shell, use
  `RICE_NO_FASTFETCH=1` antes de abrir o terminal (ou exporte no seu
  `~/.bashrc`).

## Terminal, shell e alternativas

- **`~/.config/rice/shell.sh`** — carregado pelo bloco `# >>> rice: shell >>>`
  no `~/.bashrc`; reúne histórico, cores, aliases (`ls`/`ll`/`la`/`lt` com
  `eza`, `cat` com `bat`, atalhos do rice), `zoxide`, `fzf` (cores geradas pelo
  matugen em `~/.config/rice/fzf.sh` + `fd` como busca padrão), prompt
  Starship (`~/.config/starship.toml` gerado pelo matugen) e o fastfetch
  automático ao abrir um terminal (uma vez por sessão).
- **`~/.config/fastfetch/config.jsonc`** — logo Arch estilizado, separador,
  informações do sistema e paleta de cores Material You; gerado a partir de
  `config/matugen/templates/fastfetch.jsonc`.
- **`~/.config/btop/btop.conf` + `~/.config/btop/themes/rice.theme`** — layout
  com CPU/RAM/rede/processos e tema sincronizado com o wallpaper (também abre
  ao clicar no bloco de CPU/RAM da barra).
- **`~/.config/kitty/kitty.conf`** — fonte JetBrainsMono Nerd Font, padding,
  cursor beam, abas powerline na parte inferior, transparência e tema em
  `~/.config/kitty/rice-theme.conf`.
- **`~/.config/waybar/` e `~/.config/wofi/`** — alternativas opcionais e
  tematizadas. A barra e o launcher **padrão** são os do Quickshell; não rode
  waybar junto com a barra do Quickshell (elas se sobrepõem). Para testar:

  ```bash
  # waybar no lugar da barra do Quickshell (depois volte com: qs -c rice -d)
  pkill -x qs; waybar &

  # wofi como launcher avulso (o SUPER + R continua abrindo o do Quickshell)
  wofi --show drun
  ```

  Se quiser adotar o waybar permanentemente, troque `qs -c rice -d` por
  `waybar` em `~/.config/hypr/config/autostart.lua` (e reinicie a sessão ou
  rode `hyprctl reload`). Para usar o wofi no atalho, aponte `launcher` em
  `~/.config/hypr/config/programs.lua` para `wofi --show drun`.

## Atalhos padrão

Configurados em `~/.config/hypr/config/binds.lua` e editáveis pela página
**Atalhos** do Rice Settings.

| Atalho | Ação |
|---|---|
| `SUPER + Return` | Abrir terminal (kitty) |
| `SUPER + Q` | Fechar janela |
| `SUPER + M` | Sair do Hyprland |
| `SUPER + E` | Gerenciador de arquivos (dolphin) |
| `SUPER + V` | Alternar janela flutuante |
| `SUPER + R` / `SUPER + D` | Launcher (Quickshell) |
| `SUPER + P` | Alternar pseudo-tiling |
| `SUPER + J` | Alternar split (togglesplit) |
| `SUPER + L` | Bloquear sessão (hyprlock) |
| `SUPER + I` | Rice Settings |
| `SUPER + SHIFT + W` | Rice Wallpapers |
| `SUPER + N` | Central de notificações |
| `SUPER + SHIFT + V` | Histórico do clipboard |
| `SUPER + Escape` | Menu de energia |
| `SUPER + SHIFT + P` | Conta-gotas (hyprpicker) |
| `Print` | Screenshot da região (slurp + swappy) |
| `SUPER + Print` | Screenshot da tela inteira |
| `SUPER + setas` | Foco direcional |
| `SUPER + 1…0` | Ir para o workspace 1–10 |
| `SUPER + SHIFT + 1…0` | Mover a janela para o workspace 1–10 |
| `SUPER + S` | Alternar workspace especial `magic` (scratchpad) |
| `SUPER + SHIFT + S` | Mover janela para o workspace especial |
| `SUPER + scroll` | Trocar de workspace |
| `SUPER + arrastar botões` | Mover / redimensionar janela com o mouse |
| Teclas multimídia | Volume (wpctl), brilho (brightnessctl) e player (playerctl) |

## Aplicativos em Rust

Os dois binários ficam em `rice-settings/` (código-fonte, crate `rice-settings`,
`eframe`/`egui` 0.38 + `image` + `serde_json`).

### `rice-settings`

Gerenciador completo com 7 páginas:

- **Início** — wallpaper/tema atuais, paleta Material You e serviços do rice.
- **Aparência** — modo claro/escuro, 10 esquemas Material You e paleta ao vivo.
- **Wallpaper** — abas **Meus wallpapers** (pastas monitoradas, miniaturas em
  cache, busca, aplicar, menu de contexto) e **Baixar da internet**.
- **Atalhos** — edição de `binds.lua`: alterar combinação (captura de teclas ou
  campo manual), adicionar (`hl.dsp.exec_cmd`) e remover atalhos, com detecção de
  conflito, confirmação, validação Lua e reload do Hyprland.
- **Barra & Shell** — edição visual de `~/.config/quickshell/rice/Config.js`
  (altura da barra, margens, raio, módulos visíveis, launcher, clipboard, OSD,
  notificações…), com debounce e reload suave do shell.
- **Hyprland** — **monitores e resolução** (lista os monitores ativos via
  `hyprctl monitors -j`, mostra o modo em uso e permite trocar resolução e taxa
  de atualização gravando em `monitors.lua` com reload imediato); perfis de
  performance (`max`, `balanced`, `eye_candy`), geometria (gaps, bordas,
  arredondamento), animações e teclado/mouse em `theme.lua` e `general.lua`.
- **Sistema** — versões, arquivos de configuração e manutenção.

```bash
rice-settings                         # página Início
rice-settings -p shortcuts            # atalhos de teclado
rice-settings -p hyprland             # monitores/resolução, perfis e geometria
rice-settings -p wallpaper --online   # aba de wallpapers online
rice-settings --search "cyberpunk"    # busca no Wallhaven
rice-settings --source openverse --search forest
rice-settings -p appearance
```

Opções: `-p, --page <home|appearance|wallpaper|shortcuts|shell|hyprland|system>`,
`--size <LARGURAxALTURA>`, `--folders`, `--online`,
`--source <wallhaven|openverse>`, `--search <termo>`, `--screenshot <arquivo>`,
`--screenshot-delay <ms>`, `-V/--version`, `-h/--help`.

### `rice-wallpaper`

Abre direto a página Wallpaper, com abas **Meus wallpapers** e **Baixar da
internet**, botão de engrenagem (abre o `rice-settings`) e botão de energia.

```bash
rice-wallpaper
rice-wallpaper --online --search "neon city"
```

### Wallpapers online

- **Wallhaven** (`wallhaven.cc`) — API pública v1, alta resolução, filtros de
  ordenação (Relevância, Mais vistos, Recentes) e resolução mínima (Qualquer,
  1080p, 1440p, 4K).
- **Openverse** (`api.openverse.org`) — imagens Creative Commons com autor e
  licença, miniaturas com fallback da Wikimedia. O Openverse limita buscas
  anônimas por IP; se o servidor responder HTTP 429 o app mostra uma mensagem
  amigável sugerindo o Wallhaven.
- Miniaturas 16:9 (480×270) em cache: `~/.cache/rice-settings/online-thumbs/`.
- Downloads vão para a primeira pasta monitorada (padrão `~/Pictures`), com nome
  `fonte-slug.ext`, validação da imagem, sem sobrescrever arquivos existentes e
  com atualização automática da grade local. **Baixar e aplicar** troca o
  wallpaper e o tema na hora.
- Buscas e downloads usam o `curl` do sistema com User-Agent de navegador.

Mais detalhes em [`rice-settings/README.md`](rice-settings/README.md).

## Solução de problemas

- **Openverse retorna 429** — é o limite anônimo por IP; use o Wallhaven ou
  aguarde. Buscas no Wallhaven não têm esse limite.
- **Hyprland não inicia / monitor errado** — ajuste
  `~/.config/hypr/config/monitors.lua` (`mode = "preferred"` costuma resolver).
- **Quickshell não aparece** — verifique com `qs -c rice -d` e
  `qs -c rice ipc call theme reload`; os logs ficam no stdout do `qs`.
- **Binds não aplicam** — rode `hyprctl configerrors` e `luac -p
  ~/.config/hypr/config/binds.lua`; a página Atalhos valida antes de salvar.
- **Restaurar o backup** — descompacte o arquivo indicado ao final da instalação
  em `~`:

  ```bash
  tar -xzf ~/.local/state/rice/backups/pre-install-<data>.tar.gz -C ~
  ```

## Estrutura do repositório

```text
rice/
├── install.sh                    instalador completo (deps, backup, configs, apps, tema)
├── assets/
│   ├── wallpaper.png             wallpaper padrão do rice
│   └── screenshots/              capturas usadas neste README
├── config/                       arquivos instalados em ~/.config/
│   ├── hypr/
│   │   ├── hyprland.lua          entrypoint (require("config.*"))
│   │   ├── hyprpaper.conf
│   │   ├── hypridle.conf
│   │   ├── hyprlock.conf         gerado pelo matugen
│   │   └── config/
│   │       ├── theme.lua         perfil de performance + layout
│   │       ├── colors.lua        paleta gerada pelo matugen
│   │       ├── general.lua       aparência, animações, input
│   │       ├── monitors.lua      monitores
│   │       ├── env.lua           variáveis de ambiente
│   │       ├── programs.lua      comandos padrão (terminal, launcher, scripts…)
│   │       ├── binds.lua         atalhos de teclado
│   │       ├── rules.lua         regras de janela (inclui rice-settings/wallpaper)
│   │       ├── autostart.lua     programas ao iniciar
│   │       └── permissions.lua
│   ├── quickshell/rice/          shell Quickshell (barra, launcher, OSD, etc.)
│   │   ├── shell.qml, Bar.qml, Launcher.qml, Clipboard.qml, Osd.qml,
│   │   ├── Notification*.qml, PowerMenu.qml, BarButton.qml
│   │   ├── Config.js             ajustes visuais/comportamento (editável no app)
│   │   ├── Theme.js              paleta gerada pelo matugen
│   │   └── Utils.js
│   ├── matugen/                  config.toml + templates (Hyprland, Quickshell,
│   │                             kitty, waybar, wofi, btop, fastfetch, Starship,
│   │                             fzf, hyprlock, GTK, qt6ct)
│   ├── kitty/                    kitty.conf + rice-theme.conf (gerado)
│   ├── fastfetch/                config.jsonc (gerado pelo matugen)
│   ├── btop/                     btop.conf + themes/rice.theme (gerado)
│   ├── waybar/                   config.jsonc + style.css (gerado)
│   ├── wofi/                     config + style.css (gerado)
│   ├── rice/                     shell.sh (bash: fastfetch, Starship, aliases…) +
│   │                             fzf.sh (gerado)
│   ├── starship.toml             prompt Starship (gerado pelo matugen)
│   ├── gtk-3.0/, gtk-4.0/        settings.ini + gtk.css (gerado)
│   └── qt6ct/                    qt6ct.conf + colors/rice.conf (gerado)
├── local/bin/rice/               scripts instalados em ~/.local/bin/rice/
│   ├── theme                     matugen + hyprpaper + reload de apps
│   ├── launcher, clipboard, notifications, powermenu
│   └── screenshot                região (slurp + swappy) ou tela inteira
├── rice-settings/                código-fonte Rust (rice-settings + rice-wallpaper)
│   ├── Cargo.toml, Cargo.lock
│   ├── install.sh                compila e instala só os apps
│   ├── assets/                   .desktop e ícones SVG
│   ├── src/                      app.rs, theme.rs, config.rs, backend.rs,
│   │                             online.rs, widgets.rs, pages/*.rs
│   └── README.md
├── LICENSE                       MIT
└── README.md
```

Os arquivos que precisam de caminho absoluto usam o placeholder `__HOME__`, que
o instalador troca pelo seu `$HOME` real no momento da instalação.

## Personalização

| O que mudar | Onde |
|---|---|
| Altura/margens/módulos da barra, launcher, OSD, notificações | `~/.config/quickshell/rice/Config.js` (ou página Barra & Shell) |
| Cores e constantes do Hyprland (gaps, bordas, animações) | `~/.config/hypr/config/theme.lua` (ou página Hyprland) |
| Atalhos de teclado | `~/.config/hypr/config/binds.lua` (ou página Atalhos) |
| Programas padrão (terminal, file manager, launcher…) | `~/.config/hypr/config/programs.lua` |
| Resolução e taxa de atualização dos monitores | página Hyprland (`~/.config/hypr/config/monitors.lua`) |
| Regras de janela, monitores, ambiente, autostart | `~/.config/hypr/config/{rules,monitors,env,autostart}.lua` |
| Templates do matugen (cores de apps) | `~/.config/matugen/templates/` e `config.toml` |
| Pastas de wallpapers monitoradas | página Wallpaper → **Pastas** (`~/.config/rice/wallpaper-folders.conf`) |
| Tema do kitty | `~/.config/kitty/kitty.conf` + `rice-theme.conf` (gerado) |
| Prompt, aliases, fastfetch automático, zoxide e fzf | `~/.config/rice/shell.sh` e `~/.config/starship.toml` |
| Cores/itens do fastfetch | `~/.config/matugen/templates/fastfetch.jsonc` → `~/.config/fastfetch/config.jsonc` |
| btop (layout e tema) | `~/.config/btop/btop.conf` e `~/.config/matugen/templates/btop.theme` |
| Barra/launcher alternativos | `~/.config/waybar/config.jsonc`, `~/.config/wofi/config` (+ estilos gerados) |
| Regras de blur dos painéis do Quickshell | `~/.config/hypr/config/rules.lua` |

### Script `rice/theme`

```bash
~/.local/bin/rice/theme                              # reaplica o tema salvo
~/.local/bin/rice/theme ~/Pictures/foto.png          # aplica wallpaper (mantém modo/esquema)
~/.local/bin/rice/theme ~/Pictures/foto.png light scheme-tonal-spot
~/.local/bin/rice/theme mode dark                    # troca só o modo
~/.local/bin/rice/theme scheme scheme-expressive     # troca só o esquema
~/.local/bin/rice/theme toggle                       # alterna dark <-> light
~/.local/bin/rice/theme status                       # estado atual
```

Esquemas: `scheme-vibrant` (padrão), `scheme-tonal-spot`, `scheme-content`,
`scheme-expressive`, `scheme-fidelity`, `scheme-neutral`, `scheme-rainbow`,
`scheme-fruit-salad`, `scheme-monochrome`, `scheme-smart`.

Estado salvo em `~/.local/state/rice/theme.env`; o wallpaper ativo fica no
symlink `~/.config/rice/current-wallpaper` (usado pelo hyprpaper e hyprlock).

## Requisitos

- **Arch Linux** (o instalador usa `pacman`; em outras distros instale os
  equivalentes e use `--no-deps`).
- **Hyprland 0.57+** com suporte a configuração em Lua (`~/.config/hypr/hyprland.lua`).
- **Quickshell 0.3+**, **matugen 4.2+**, `kitty`, `fastfetch`, `btop`,
  `starship`, `eza`, `zoxide`, `bat`, `fzf`, `fd`, `curl`, `lua`/`luac`,
  `python3`. `waybar` e `wofi` são opcionais (alternativas já tematizadas).
- Sessão Wayland (greetd/tuigreet, SDDM ou início por TTY com `Hyprland`/`uwsm`).
- Para compilar os apps: Rust/Cargo e um linker (`gcc`/`clang` — `base-devel`).
  Sem Rust, use `./install.sh --prebuilt`.

## Créditos

- [Hyprland](https://hypr.land) · [Quickshell](https://quickshell.org) ·
  [matugen](https://github.com/InioX/matugen) · [eframe/egui](https://github.com/emilk/egui)
- [Wallhaven](https://wallhaven.cc) e [Openverse](https://openverse.org) pelas
  APIs de busca de wallpapers.
- [Arch Linux](https://archlinux.org) e os temas Materia, Papirus, Vimix,
  Inter e JetBrainsMono Nerd Font.

## Licença

[MIT](LICENSE) © VulgoM3
