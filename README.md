# Rice — Hyprland 0.57 + Quickshell + matugen

[![Arch Linux](https://img.shields.io/badge/Arch%20Linux-1793d1?logo=archlinux&logoColor=white)](https://archlinux.org)
[![Hyprland](https://img.shields.io/badge/Hyprland-0.57-58e1ff)](https://hypr.land)
[![Rust](https://img.shields.io/badge/Rust-eframe%20%2F%20egui%200.38-b7410e?logo=rust&logoColor=white)](rice-settings/)
[![License](https://img.shields.io/badge/licen%C3%A7a-MIT-green)](LICENSE)

Rice completo para **Arch Linux** com **Hyprland 0.57** (configuração em Lua),
**Quickshell 0.3** e tema dinâmico **Material You** gerado pelo **matugen 4** a
partir do wallpaper. Inclui dois aplicativos em Rust — **Rice Settings** e
**Rice Wallpapers** — para trocar tema, wallpaper, barra/Config.js, Hyprland,
**energia/tela (hypridle)**, **atalhos de teclado** e **baixar wallpapers da
internet** (Wallhaven e Openverse).

Tudo é instalado por um único script: [`install.sh`](install.sh).

![Desktop do Rice](imagens/desktop.png)

## Destaques

- **Tema em tempo real** — wallpaper + modo (`dark`/`light`) + esquema de cores
  (10 esquemas Material You) via `~/.local/bin/rice/theme` (matugen), aplicado em
  Hyprland, Quickshell, kitty, waybar, wofi, btop, fastfetch, Starship, fzf,
  hyprlock, GTK 3/4 e Qt (qt6ct).
- **Temas individuais dos apps** — página **Temas dos apps** no Rice Settings
  (ou CLI `~/.local/bin/rice/app-theme`): Waybar, wofi, kitty, btop, fastfetch,
  Starship, fzf, hyprlock, GTK 3/4 e Qt podem seguir o **Material You** do
  wallpaper ou usar um preset próprio (**Catppuccin Mocha/Latte, Tokyo Night,
  Nord, Dracula, Gruvbox Dark, Rosé Pine, Everforest Dark, Kanagawa**), com
  opção de aplicar um preset a todos de uma vez. O script `theme` reaplica os
  temas individuais depois de cada troca de wallpaper/modo/esquema.
- **Quickshell** (`qs -c rice`) — barra superior flutuante com blur (efeito de
  vidro), workspaces, janela ativa, mídia (MPRIS), relógio, bandeja, rede,
  Bluetooth, volume, CPU/RAM, notificações (toasts + central), histórico de
  clipboard, OSD de volume e menu de energia (o botão do launcher na barra abre
  o wofi por padrão; o launcher interno continua disponível em `Launcher.qml`).
- **Launcher wofi** — o **wofi** é o launcher padrão do rice (`SUPER + R`,
  `SUPER + D` e botão da barra), com busca fuzzy, ícones e tema gerado pelo
  matugen (ou um preset próprio em **Temas dos apps**).
- **Painel do relógio** — clique no relógio (na barra do Quickshell ou do
  Waybar) abre um painel de vidro com a **mídia em reprodução** (capa, título,
  artista, play/pause, anterior/próximo e barra de progresso com **seek** via
  MPRIS) e o **sistema ao vivo**: CPU, RAM (usada/total) e GPU (uso,
  temperatura e VRAM) com barras e porcentagem, atualizados a cada 2 s.
- **Terminal e shell** — **fastfetch** personalizado (logo Arch + informações do
  sistema nas cores do tema), prompt **Starship**, aliases modernos (`eza`,
  `bat`, `zoxide`, `fzf`, `fd`), **btop** com tema do matugen e **kitty**
  ajustado (abas powerline, cursor beam, transparência). Tudo carregado pelo
  `~/.bashrc` via `~/.config/rice/shell.sh`.
- **Waybar alternativa** — config completa e tematizada de **waybar** (ilhas
  de vidro, workspaces, janela ativa, relógio, bandeja, rede, Bluetooth,
  volume, CPU/RAM e energia), já instalada e pronta. A barra do Quickshell
  detecta o Waybar e se **oculta automaticamente** enquanto ele estiver rodando
  (e volta quando ele para), então as duas nunca se sobrepõem; o relógio de
  ambas abre o mesmo painel de mídia/sistema.
- **Blur dos painéis** — regras `hl.layer_rule()` em `rules.lua` dão efeito de
  vidro à barra, painel do relógio, launcher, clipboard, menu de energia,
  notificações e OSD do Quickshell (respeitando o perfil de performance: sem
  blur em `max`).
- **Rice Settings** (`rice-settings`) — gerenciador completo: Início, Aparência,
  **Temas dos apps**, Wallpaper, **Atalhos**, Barra & Shell, Hyprland (incluindo
  **resolução dos monitores**), **Energia** e Sistema.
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
- **Energia e tela (idle)** — página **Energia**: liga/desliga e ajusta os
  tempos de **reduzir o brilho**, **bloquear a tela** (hyprlock), **apagar a
  tela** (DPMS) e **suspender**, com presets (**Padrão do rice**, **Economia de
  energia**, **Só bloquear**). Grava `~/.config/hypr/hypridle.conf` preservando o
  bloco `general` e listeners personalizados, e ao aplicar reinicia o `hypridle`
  para reler o arquivo (com status do serviço ao vivo).
- **Hyprland em Lua** — configuração modular em `~/.config/hypr/config/*.lua`
  (tema, monitores, ambiente, geral, binds, regras, autostart, programas).
- **Instalador automático** — instala dependências pelo `pacman`, faz backup das
  configurações atuais, instala configs/scripts, compila os apps Rust (ou baixa
  binários prontos) e gera o tema inicial.

## Capturas de tela

Todas as capturas ficam em [`imagens/`](imagens/) (clique para ver em tamanho real).

### Desktop, Quickshell e Waybar

| | |
|---|---|
| **Desktop** — wallpaper, barra flutuante do Quickshell e módulos | **Painel do relógio** — mídia (MPRIS) com capa, seek e controles + CPU/RAM/GPU ao vivo |
| ![Desktop](imagens/desktop.png) | ![Painel do relógio](imagens/dashboard.png) |
| **Painel do relógio** — mídia pausada | **Painel do relógio** — sem player tocando |
| ![Painel pausado](imagens/dashboard-pausado.png) | ![Painel sem player](imagens/dashboard-sem-player.png) |
| **Launcher** — busca fuzzy com ícones e dicas de teclado | **Clipboard** — histórico do `cliphist` com busca e preview |
| ![Launcher](imagens/launcher.png) | ![Clipboard](imagens/clipboard.png) |
| **Menu de energia** — bloquear, sair, suspender, reiniciar, desligar | **Central de notificações** — histórico, DND e limpeza |
| ![Menu de energia](imagens/menu-energia.png) | ![Notificações](imagens/notificacoes.png) |
| **Toast de notificação** — aparece no canto superior direito | **OSD de volume** — feedback ao ajustar o som |
| ![Toast](imagens/notificacao-toast.png) | ![OSD de volume](imagens/osd-volume.png) |
| **Terminal** — kitty com fastfetch e tema do matugen | **btop** — monitor de sistema com o tema do wallpaper |
| ![Terminal com fastfetch](imagens/terminal-fastfetch.png) | ![btop](imagens/btop.png) |
| **hyprlock** — tela de bloqueio com blur e data em pt_BR | **Waybar** — barra alternativa com ilhas de vidro |
| ![hyprlock](imagens/hyprlock.png) | ![Waybar](imagens/waybar.png) |
| **Waybar + painel do relógio** — o mesmo painel abre pelo relógio da Waybar | **Waybar + wofi** — launcher wofi tematizado com a paleta do wallpaper |
| ![Waybar com painel](imagens/waybar-dashboard.png) | ![Waybar e wofi](imagens/waybar-wofi.png) |

### Rice Settings e Rice Wallpapers

| | |
|---|---|
| **Início** — visão geral, paleta e serviços | **Aparência** — modo, esquemas e paleta |
| ![Início](imagens/rice-settings-inicio.png) | ![Aparência](imagens/rice-settings-aparencia.png) |
| **Wallpapers** — aba Meus wallpapers | **Wallpapers online** — busca no Wallhaven |
| ![Wallpapers](imagens/rice-settings-wallpaper.png) | ![Wallpapers online](imagens/rice-settings-wallpaper-online.png) |
| **Atalhos** — edição de `binds.lua` | **Hyprland** — resolução dos monitores, perfis e geometria |
| ![Atalhos](imagens/rice-settings-atalhos.png) | ![Hyprland](imagens/rice-settings-hyprland.png) |
| **Barra & Shell** — edição de `Config.js` | **Energia** — idle, DPMS, bloqueio e suspensão (hypridle) |
| ![Barra & Shell](imagens/rice-settings-barra-shell.png) | ![Energia](imagens/rice-settings-energia.png) |
| **Temas dos apps** — tema próprio para Waybar, wofi, kitty, btop, fastfetch… | |
| ![Temas dos apps](imagens/rice-settings-temas-apps.png) | |
| **Sistema** — informações do ambiente e diagnóstico | **Rice Wallpapers** — app dedicado de wallpapers |
| ![Sistema](imagens/rice-settings-sistema.png) | ![Rice Wallpapers](imagens/rice-wallpaper.png) |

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
4. **Scripts** — instala `theme`, `app-theme`, `launcher`, `clipboard`,
   `notifications`, `powermenu`, `dashboard` e `screenshot` em
   `~/.local/bin/rice/`, garante
   `~/.local/bin` no `PATH` do bash/zsh e adiciona o bloco
   `# >>> rice: shell >>>` no `~/.bashrc` (carrega `~/.config/rice/shell.sh`:
   fastfetch, Starship, aliases, zoxide e fzf).
5. **Wallpaper padrão** — copia `assets/wallpaper.png` para
   `~/Pictures/wallpaper.png` somente se ainda não existir um wallpaper ali.
6. **Apps Rust** — compila `rice-settings` e `rice-wallpaper` (release) com
   Cargo e instala binários, ícones e arquivos `.desktop`. Se a compilação
   falhar (ou `cargo` não existir), baixa os binários prontos da release
   `v0.3.0` do GitHub e **confere o `SHA256SUMS`** antes de instalar.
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
  ~/.local/bin/rice/app-theme list
  ~/.local/bin/rice/app-theme set waybar catppuccin-mocha
  ~/.local/bin/rice/app-theme reset
  ```

  Todos os apps (Quickshell, kitty, waybar, wofi, btop, fastfetch, Starship,
  fzf, GTK, Qt) leem os arquivos gerados pelo matugen — ao trocar o tema pelo
  app ou pelo comando acima, eles acompanham a nova paleta (o `theme` também
  recarrega o waybar se estiver rodando). Exceções: apps com um tema próprio
  escolhido em **Temas dos apps** (ou via `app-theme set`) continuam com o
  preset escolhido e são reaplicados automaticamente pelo `theme`.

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
- **`~/.config/wofi/` e `~/.config/waybar/`** — **wofi** é o launcher padrão
  (botão da barra, `SUPER + R` e `SUPER + D`), com config e estilo tematizado;
  **waybar** é a barra alternativa opcional. Quando o Waybar está rodando, a
  barra do Quickshell se esconde sozinha (o Quickshell continua ativo para
  painéis, notificações, clipboard, OSD, menu de energia e painel do relógio).
  Para testar:

  ```bash
  # abrir o launcher wofi
  wofi --show drun

  # waybar no lugar da barra do Quickshell (a barra do Quickshell se oculta)
  waybar &
  ```

  Ao fechar o Waybar (`pkill -x waybar`), a barra do Quickshell volta em ~2 s.
  Se quiser adotar o waybar permanentemente, troque `qs -c rice -d` por
  `waybar` em `~/.config/hypr/config/autostart.lua` (e reinicie a sessão ou
  rode `hyprctl reload`), mantendo `qs -c rice -d` para os painéis. Para voltar
  ao launcher interno do Quickshell, aponte `launcher` em
  `~/.config/hypr/config/programs.lua` para
  `home .. "/.local/bin/rice/launcher"`, ajuste o `on-click` do
  `custom/launcher` do Waybar para `~/.local/bin/rice/launcher` e mude
  `launcherUseWofi` para `false` em `~/.config/quickshell/rice/Config.js`.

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
| `SUPER + R` / `SUPER + D` | Launcher (wofi) |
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
| Clique no relógio | Painel do relógio (mídia + CPU/RAM/GPU); no Waybar, clique direito abre as notificações |

O script `~/.local/bin/rice/dashboard` abre o painel do relógio por linha de
comando (IPC `dashboard`: `toggle`/`open`/`close`).

## Aplicativos em Rust

Os dois binários ficam em `rice-settings/` (código-fonte, crate `rice-settings`,
`eframe`/`egui` 0.38 + `image` + `serde_json`).

### `rice-settings`

Gerenciador completo com 9 páginas:

- **Início** — wallpaper/tema atuais, paleta Material You e serviços do rice.
- **Aparência** — modo claro/escuro, 10 esquemas Material You, paleta ao vivo e
  atalho para os temas individuais dos apps.
- **Temas dos apps** — escolha o tema de cada aplicativo (Waybar, wofi, kitty,
  btop, fastfetch, Starship, fzf, hyprlock, GTK 3/4 e Qt6CT): Material You
  (segue o wallpaper) ou um preset pronto (Catppuccin Mocha/Latte, Tokyo Night,
  Nord, Dracula, Gruvbox Dark, Rosé Pine, Everforest Dark, Kanagawa), com
  prévia das cores, aplicação individual ou em todos de uma vez e reload
  imediato dos apps suportados. Estado em
  `~/.local/state/rice/app-themes.json`; lógica no script `rice/app-theme`.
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
- **Energia** — idle e tela (`hypridle.conf`): reduzir brilho, bloquear a tela,
  apagar a tela (DPMS) e suspender automática, com toggles, sliders de tempo,
  presets e status do `hypridle`; ao aplicar, reinicia o daemon.
- **Sistema** — versões, arquivos de configuração e manutenção.

```bash
rice-settings                         # página Início
rice-settings -p shortcuts            # atalhos de teclado
rice-settings -p hyprland             # monitores/resolução, perfis e geometria
rice-settings -p power                # energia e tela (hypridle)
rice-settings -p wallpaper --online   # aba de wallpapers online
rice-settings --search "cyberpunk"    # busca no Wallhaven
rice-settings --source openverse --search forest
rice-settings -p appearance
rice-settings -p app-themes           # temas individuais dos apps
```

Opções: `-p, --page <home|appearance|app-themes|wallpaper|shortcuts|shell|hyprland|power|system>`,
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
│   └── wallpaper.png             wallpaper padrão do rice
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
│   ├── quickshell/rice/          shell Quickshell (barra, painéis, notificações, OSD etc.)
│   │   ├── shell.qml, Bar.qml, Dashboard.qml, Launcher.qml, Clipboard.qml,
│   │   ├── Osd.qml, Notification*.qml, PowerMenu.qml, BarButton.qml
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
│   ├── rice/                     shell.sh (bash: fastfetch, Starship, aliases…),
│   │                             fzf.sh (gerado) e app-themes.json (catálogo de
│   │                             temas prontos + apps/templates para o app-theme)
│   ├── starship.toml             prompt Starship (gerado pelo matugen)
│   ├── gtk-3.0/, gtk-4.0/        settings.ini + gtk.css (gerado)
│   └── qt6ct/                    qt6ct.conf + colors/rice.conf (gerado)
├── local/bin/rice/               scripts instalados em ~/.local/bin/rice/
│   ├── theme                     matugen + hyprpaper + reload de apps + overrides dos apps
│   ├── app-theme                 temas individuais de Waybar, wofi, kitty, btop, fastfetch, Starship, fzf, hyprlock, GTK e Qt
│   ├── launcher                  launcher interno do Quickshell (fallback; padrão = wofi)
│   ├── clipboard, notifications, powermenu, dashboard
│   └── screenshot                região (slurp + swappy) ou tela inteira
├── imagens/                      capturas de tela (desktop, painéis, apps, Waybar, hyprlock)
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
| Altura/margens/módulos da barra, launcher, OSD, notificações, painel do relógio (`dashboardWidth`) | `~/.config/quickshell/rice/Config.js` (ou página Barra & Shell) |
| Cores e constantes do Hyprland (gaps, bordas, animações) | `~/.config/hypr/config/theme.lua` (ou página Hyprland) |
| Atalhos de teclado | `~/.config/hypr/config/binds.lua` (ou página Atalhos) |
| Programas padrão (terminal, file manager, launcher…) | `~/.config/hypr/config/programs.lua` |
| Tempos de idle, brilho, bloqueio, DPMS e suspensão | página Energia (`~/.config/hypr/hypridle.conf`) |
| Resolução e taxa de atualização dos monitores | página Hyprland (`~/.config/hypr/config/monitors.lua`) |
| Regras de janela, monitores, ambiente, autostart | `~/.config/hypr/config/{rules,monitors,env,autostart}.lua` |
| Templates do matugen (cores de apps) | `~/.config/matugen/templates/` e `config.toml` |
| Pastas de wallpapers monitoradas | página Wallpaper → **Pastas** (`~/.config/rice/wallpaper-folders.conf`) |
| Tema do kitty | `~/.config/kitty/kitty.conf` + `rice-theme.conf` (gerado) |
| Prompt, aliases, fastfetch automático, zoxide e fzf | `~/.config/rice/shell.sh` e `~/.config/starship.toml` |
| Cores/itens do fastfetch | `~/.config/matugen/templates/fastfetch.jsonc` → `~/.config/fastfetch/config.jsonc` |
| btop (layout e tema) | `~/.config/btop/btop.conf` e `~/.config/matugen/templates/btop.theme` |
| Launcher padrão (wofi x Quickshell) | `~/.config/hypr/config/programs.lua` e `launcherUseWofi` em `~/.config/quickshell/rice/Config.js` |
| Barra alternativa (waybar) e visual do wofi | `~/.config/waybar/config.jsonc`, `~/.config/wofi/config` (+ estilos gerados) |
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
  `python3`. `waybar` é opcional (barra alternativa tematizada); `wofi` é o
  launcher padrão.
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
