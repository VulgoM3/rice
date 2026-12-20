# Rice Settings

Gerenciador de configuração e troca de wallpapers em tempo real para o rice
Hyprland 0.57 + Quickshell 0.3 + matugen 4.2, escrito em **Rust** com
[`eframe`/`egui` 0.38](https://github.com/emilk/egui).

São dois binários no mesmo crate:

| Binário | Função |
|---|---|
| `rice-settings` | Gerenciador completo: Início, Aparência, Temas dos apps, Wallpaper, Atalhos, Barra & Shell, Hyprland, Energia e Sistema |
| `rice-wallpaper` | App dedicado de wallpapers — abre direto na página Wallpaper (com botão de engrenagem que abre o `rice-settings`) |

A interface é desenhada pelo próprio app (sem GTK/QML): lê a paleta Material You
de `~/.config/quickshell/rice/Theme.js` e se atualiza ao vivo quando o tema muda
por fora (via script `rice/theme`), além de usar as fontes Inter e JetBrainsMono
Nerd Font do sistema.

## Recursos

- **Tema em tempo real** — trocar wallpaper, modo (`dark`/`light`) ou esquema de
  cores chama `~/.local/bin/rice/theme <wallpaper> <modo> <esquema>`, que roda o
  matugen, atualiza Hyprland/Quickshell/kitty/GTK/Qt e recarrega o shell.
  A paleta e o tema da própria janela mudam na hora.
- **Temas dos aplicativos (`app-theme`)** — página **Temas dos apps**: Waybar,
  wofi, kitty, btop, fastfetch, Starship, fzf, hyprlock, GTK 3/4 e Qt6CT podem
  seguir o Material You do wallpaper ou usar um preset próprio (**Catppuccin
  Mocha/Latte, Tokyo Night, Nord, Dracula, Gruvbox Dark, Rosé Pine, Everforest
  Dark, Kanagawa**). O catálogo (presets, roles de cor, templates e arquivos de
  saída) fica em `~/.config/rice/app-themes.json`; as escolhas ficam em
  `~/.local/state/rice/app-themes.json`; a aplicação roda
  `~/.local/bin/rice/app-theme`. A página mostra a prévia das cores de cada
  app, permite escolher o preset por app ou aplicar um preset em todos de uma
  vez, além de restaurar o Material You em todos. O `theme` reaplica os
  overrides automaticamente depois de cada troca de wallpaper/modo/esquema, e
  Waybar/kitty recebem reload imediato (`SIGUSR2`/`SIGUSR1`).
- **Wallpapers** — grade virtualizada com miniaturas 16:9 geradas em segundo
  plano (cache em `~/.cache/rice-settings/thumbs`), busca por nome/pasta,
  gerenciamento de pastas monitoradas (recursivo até 4 níveis, config em
  `~/.config/rice/wallpaper-folders.conf`), reescanear, menu de contexto
  (aplicar, abrir local, copiar caminho). Arquivos corrompidos aparecem com
  aviso e são rejeitados sem alterar o tema atual.
- **Wallpapers online** — aba **Baixar da internet** na página Wallpaper (no
  `rice-settings` e no `rice-wallpaper`): busca por termo no **Wallhaven**
  (wallhaven.cc, alta resolução) e no **Openverse** (imagens Creative Commons
  com autor e licença), filtros de ordenação e resolução mínima (Qualquer,
  1080p, 1440p, 4K), miniaturas 16:9 em cache
  (`~/.cache/rice-settings/online-thumbs`), paginação e botões **Baixar** e
  **Baixar e aplicar**. O download vai para a primeira pasta monitorada
  (padrão `~/Pictures`) com nome sanitizado, validação da imagem e sem
  sobrescrever arquivos existentes; ao concluir, a grade local é atualizada
  automaticamente. O Openverse tem limite de requisições anônimas — se o
  servidor recusar, o app avisa e sugere o Wallhaven.
- **Atalhos de teclado (`binds.lua`)** — página **Atalhos** lista os atalhos de
  `~/.config/hypr/config/binds.lua` agrupados por seção, com filtro por tecla,
  ação ou comando. Permite alterar a combinação de um atalho (capturando as
  teclas pressionadas ou digitando manualmente), adicionar um novo atalho
  (`hl.dsp.exec_cmd`) e remover atalhos, com confirmação e aviso de conflito.
  As edições são pontuais (preservam comentários, loops de workspaces e o
  resto do arquivo), validadas com `luac -p`, gravadas atomicamente e
  aplicadas com `hyprctl reload` + conferência de `hyprctl configerrors`.
- **Barra & Shell (`Config.js`)** — sliders, toggles e campos para tipografia,
  barra, módulos visíveis, launcher, clipboard, OSD e notificações.
  Escrita atômica (debounce 450 ms, preserva comentários e o resto do arquivo),
  auto-reload do Quickshell após ~260 ms (com retry caso o shell ainda esteja
  ocupado com a recarga anterior) e botão **Aplicar agora**.
- **Monitores e resolução (`monitors.lua`)** — na página **Hyprland** o app
  consulta `hyprctl monitors -j`, lista os monitores ativos com a resolução em
  uso e oferece um seletor com os modos suportados (`availableModes`),
  `preferred`, `highres` e `highrr`. A troca é gravada na regra do monitor em
  `~/.config/hypr/config/monitors.lua` (preservando comentários e as demais
  regras; com vários monitores cria uma regra específica para o output),
  validada com `luac -p` e aplicada na hora via `hyprctl reload` + conferência
  de `hyprctl configerrors`. O card também avisa quando o modo ativo difere do
  configurado e tem botão para atualizar a detecção.
- **Hyprland (`theme.lua` / `general.lua`)** — perfis `max`/`balanced`/`eye_candy`,
  geometria (gaps, borda, arredondamento, rounding_power) e teclado/mouse
  (layout, variante, opções, sensibilidade). Valida antes de gravar; se o Lua
  ficar inválido, recarrega os valores do disco e mostra o erro. Auto-reload do
  Hyprland após ~320 ms + botão **Aplicar agora**.
- **Energia (`hypridle.conf`)** — página **Energia**: reduzir brilho,
  bloquear a tela (`loginctl lock-session` → hyprlock), apagar a tela (DPMS via
  `hyprctl dispatch 'hl.dsp.dpms(...)'`) e suspender (`systemctl suspend`), cada
  um com toggle e tempo próprio, além de brilho ao reduzir e presets (**Padrão do
  rice**, **Economia de energia**, **Só bloquear**). O parser/escritor preserva o
  bloco `general`, diretivas e listeners personalizados; listeners gerenciados
  desativados ficam comentados com `# rice:desativado`. Ao aplicar, o backend
  reinicia o `hypridle` (SIGTERM → confirma saída → novo PID) para reler o
  arquivo, e o status do serviço aparece na página.
- **Sincronização externa** — alterações feitas por fora em `Config.js`,
  `theme.lua`, `general.lua`, `monitors.lua`, `hypridle.conf`, `binds.lua`,
  `programs.lua`, `Theme.js`, `theme.env` ou nos arquivos de temas dos apps
  (`app-themes.json` do catálogo e do estado) são detectadas por mtime (~900 ms)
  e refletidas na interface aberta.
- **Sistema** — versões de Hyprland/Quickshell/matugen, status dos serviços,
  atalhos para abrir os arquivos/pastas de configuração, limpeza de cache e
  ações de manutenção.
- **Página Início** — wallpaper atual, modo/esquema, paleta de 12 cores,
  status ao vivo dos serviços e perfil de performance.

## Uso

```bash
rice-settings                         # gerenciador completo (página Início)
rice-settings -p shortcuts            # abre direto nos atalhos de teclado
rice-settings -p app-themes           # temas individuais dos apps (Waybar, wofi, kitty…)
rice-settings -p power                # energia e tela (hypridle)
rice-settings -p wallpaper --online   # abre a aba de wallpapers online
rice-settings --search "cyberpunk"    # busca no Wallhaven e mostra os resultados
rice-settings -p wallpaper --source openverse --search forest
rice-wallpaper --online --search "neon city"   # app de wallpapers já na busca online
```

Atalhos do Hyprland (em `~/.config/hypr/config/binds.lua`):

- `SUPER + I` → `rice-settings`
- `SUPER + SHIFT + W` → `rice-wallpaper`

Ambas as janelas têm windowrule de janela flutuante centralizada em
`~/.config/hypr/config/rules.lua` (classe `rice-settings` / `rice-wallpaper`) e
entradas em `~/.local/share/applications` com ícones em
`~/.local/share/icons/hicolor/scalable/apps`.

### Opções de linha de comando

```
-p, --page <home|appearance|app-themes|wallpaper|shortcuts|shell|hyprland|power|system>
                              página inicial
    --size <LARGURAxALTURA>   tamanho inicial da janela (padrão 1140x760 / 1180x780)
    --folders                 abre o gerenciador de pastas de wallpapers
    --online                  abre a aba de wallpapers da internet
    --source <fonte>          fonte da busca online: wallhaven ou openverse
    --search <termo>          busca wallpapers online (implica --online)
    --screenshot <arquivo>    salva um screenshot da janela e sai (debug)
    --screenshot-delay <ms>   atraso antes do screenshot (padrão: 1500)
-V, --version                 mostra a versão
-h, --help                    mostra a ajuda
```

## Compilação e instalação

```bash
cd ~/Projetos/rice/rice-settings
cargo build --release
./install.sh
```

O `install.sh` compila em release e copia os binários para `~/.local/bin`,
ícones para `~/.local/share/icons/hicolor/scalable/apps` e os `.desktop` para
`~/.local/share/applications`.

### Ambiente deste Arch (sem `base-devel`)

O sistema não tem `gcc`, `cc`, `pkg-config` nem `gtk4-dev`; o toolchain Rust
foi instalado via rustup (`~/.cargo`, `~/.rustup`; `cargo`/`rustc` também estão
linkados em `~/.local/bin`). Para linkar/compilar sem o gcc do sistema, o
projeto usa `.cargo/config.toml`, que aponta para um wrapper persistente em
`~/.local/share/rice-settings/toolchain/` (toolchain extraído; independente de
`/tmp`). Assim `cargo build --release` funciona direto, sem exportar variáveis.

Em uma máquina com `gcc` e `pkg-config` instalados, basta apagar
`.cargo/config.toml` e compilar normalmente.

### Dependências Rust principais

- `eframe` 0.38.1 / `egui` 0.38.1 (features `glow`, `wayland`, `x11`, `default_fonts`)
- `image` 0.25.10 (PNG, JPEG, WebP, BMP, GIF)
- `serde_json` 1 (respostas das APIs do Wallhaven e Openverse)

Os downloads e buscas online usam o `curl` do sistema (com User-Agent de
navegador); as miniaturas são decodificadas e recortadas em 480x270 com a
crate `image`.

## Arquivos lidos e editados

| Arquivo | Uso |
|---|---|
| `~/.config/quickshell/rice/Config.js` | Config do shell (editado com escrita atômica) |
| `~/.config/quickshell/rice/Theme.js` | Paleta gerada pelo matugen (somente leitura) |
| `~/.config/hypr/config/theme.lua` | Perfil/geometria (editado) |
| `~/.config/hypr/config/general.lua` | Input: layout/teclado/sensibilidade (editado) |
| `~/.config/hypr/config/monitors.lua` | Monitores: resolução/taxa de atualização (editado; modo ativo lido via `hyprctl monitors -j`) |
| `~/.config/hypr/hypridle.conf` | Energia/idle: brilho, bloqueio, DPMS e suspensão (editado pela página Energia; `general` e listeners personalizados preservados) |
| `~/.config/hypr/config/binds.lua` | Atalhos de teclado (editado pela página Atalhos) |
| `~/.config/hypr/config/programs.lua` | Programas usados pelos atalhos (lido para descrever ações) |
| `~/.local/bin/rice/theme` | Aplica wallpaper/modo/esquema (chamado pelo backend) |
| `~/.local/bin/rice/app-theme` | Aplica/restaura os temas individuais dos apps (chamado pelo backend) |
| `~/.config/rice/app-themes.json` | Catálogo de temas prontos, apps, templates e saídas (lido) |
| `~/.local/state/rice/app-themes.json` | Apps com tema próprio; ausente = Material You (lido) |
| `~/.config/matugen/templates/` | Templates usados para gerar o tema de cada app (lidos por `app-theme`) |
| `~/.local/state/rice/theme.env` | Estado atual do tema (lido) |
| `~/.config/rice/current-wallpaper` | Symlink para o wallpaper ativo (lido) |
| `~/.config/rice/wallpaper-folders.conf` | Pastas monitoradas (padrão: `~/Pictures`) |
| `~/.cache/rice-settings/thumbs/` | Miniaturas 384x216 dos wallpapers locais (cache descartável) |
| `~/.cache/rice-settings/online-thumbs/` | Miniaturas 480x270 dos resultados online (cache descartável) |

### Robustez no script `rice/theme`

Durante os testes foram corrigidos dois pontos no script de tema:

1. O matugen agora roda **antes** de salvar `theme.env`/trocar o symlink; se a
   imagem for inválida ou o esquema não existir, o script falha e o tema atual
   permanece intacto.
2. O `hyprpaper` 0.8+ não aceita mais o IPC com monitor vazio (`",caminho"`).
   O script aplica o wallpaper em cada monitor obtido de `hyprctl monitors -j`
   (com fallback por texto), garantindo que a área de trabalho mude de fato.

## Estrutura do código

```
src/
  lib.rs            exporta os módulos
  app.rs            estado do app, CLI, tema/estilos, backend, atalhos, online, screenshot
  app_themes.rs     catálogo/estado dos temas individuais dos apps e prévia de cores
  theme.rs          estado do tema, leitura de Theme.js e paleta Material
  config.rs         parse/escrita pontual de Config.js, theme.lua, general.lua, monitors.lua, hypridle.conf, binds.lua e pastas
  backend.rs        worker de comandos (tema, reloads, reinício do hypridle, abrir), monitores (hyprctl), miniaturas e scan
  online.rs         busca/download online (Wallhaven/Openverse via curl), thumbs e workers
  widgets.rs        componentes visuais (cards, segmented, toggles, sliders, inputs…)
  pages/
    mod.rs          roteamento, topbar do app de wallpapers, footer e helpers
    home.rs         visão geral, paleta, serviços, perfil de performance
    appearance.rs   modo, esquemas de cor, paleta, atalho para Temas dos apps
    app_themes.rs   temas individuais de Waybar, wofi, kitty, btop, fastfetch, Starship, fzf, hyprlock, GTK e Qt
    wallpaper.rs    abas, faixa do tema atual, pastas, toolbar, grade virtualizada
    wallpaper_online.rs  busca, filtros, grade de resultados e paginação online
    shortcuts.rs    página de atalhos de teclado (binds.lua)
    shell.rs        edição de Config.js
    hyprland.rs     monitores/resolução (monitors.lua), perfis, geometria e teclado/mouse
    power.rs        energia/idle (hypridle.conf): presets, tempos, brilho e status do serviço
    system.rs       versões, arquivos de configuração e manutenção
  bin/
    rice-settings.rs
    rice-wallpaper.rs
assets/             ícones SVG e arquivos .desktop
```
