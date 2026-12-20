// Configuração do shell do rice (Quickshell) — edite aqui para ajustar o visual/comportamento.
// Este arquivo é JavaScript "puro" (sem QML): mudanças exigem recarregar o shell
// (`qs -c rice ipc call theme reload` ou `qs kill rice && qs -c rice -d`).
.pragma library

// ----- Tipografia e forma -----
var fontFamily = "Inter";
var iconFontFamily = "JetBrainsMono Nerd Font";
var fontSize = 13;
var iconSize = 15;

// ----- Barra -----
var barHeight = 38;
var barMargin = 8;              // margem em relação às bordas da tela
var barRadius = 13;
var barBackgroundOpacity = 0.90;
var barSpacing = 2;

// Módulos visíveis na barra
var showLauncherButton = true;
var showWorkspaces = true;
var showActiveWindow = true;
var showMedia = true;
var showClock = true;
var showNotifications = true;
var showTray = true;
var showNetwork = true;
var showBluetooth = true;
var showVolume = true;
var showSystemStats = true;
var showPowerButton = true;

var workspaceCount = 5;

// ----- Launcher -----
// true = wofi (padrão: SUPER + R / SUPER + D e botão da barra)
// false = launcher interno do Quickshell
var launcherUseWofi = true;
var launcherWidth = 640;
var launcherTopMargin = 130;
var launcherMaxResults = 9;

// ----- Clipboard -----
var clipboardWidth = 600;
var clipboardTopMargin = 120;
var clipboardMaxEntries = 150;

// ----- OSD -----
var osdWidth = 300;
var osdHeight = 46;
var osdTimeout = 1500;          // ms visível após mudar volume
var volumeStep = 0.05;

// ----- Notificações -----
var notificationWidth = 380;
var notificationTimeout = 5000; // ms (quando o app não define expiração)
var notificationMaxToasts = 4;
var notificationHistoryMax = 40;

// ----- Painel do relógio (mídia + CPU/RAM/GPU) -----
var dashboardWidth = 440;           // largura do painel aberto pelo relógio
var hideBarWhenWaybarRunning = true; // evita duas barras sobrepostas com o Waybar

// ----- Polling de sistema (rede/bluetooth) e stats -----
// Script único (bash) que alimenta a barra e o painel do relógio.
// Saída: NET <eth|wifi|none> · BT <yes/no> <0|1> · STAT <cpu%> <ram%> <usada_kb> <total_kb>
//        · GPU <flag> <uso%> <vram_usada_b> <vram_total_b> <temp_c> <nome>
var sysPollScript = `
while :; do
  st=none
  if nmcli -t -f TYPE,STATE device status 2>/dev/null | grep -q '^ethernet:connected'; then
    st=eth
  elif nmcli -t -f TYPE,STATE device status 2>/dev/null | grep -q '^wifi:connected'; then
    st=wifi
  fi
  printf 'NET %s\\n' "$st"
  if bluetoothctl show 2>/dev/null | grep -q 'Powered: yes'; then
    if bluetoothctl devices Connected 2>/dev/null | grep -q .; then btp="yes 1"; else btp="yes 0"; fi
  else
    btp="no 0"
  fi
  printf 'BT %s\\n' "$btp"
  sleep 8
done
`;

var barDetectScript = `
# Avisa o shell quando o Waybar começa/termina (para não sobrepor as duas barras).
last=""
while :; do
  if pgrep -x waybar >/dev/null 2>&1; then cur=waybar; else cur=none; fi
  if [ "$cur" != "$last" ]; then printf '%s\\n' "$cur"; last="$cur"; fi
  sleep 2
done
`;

var statsScript = `
read -r _ u n s i w irq sirq st _ < /proc/stat
pt=$((u+n+s+i+w+irq+sirq+st)); pi=$((i+w))
gpudir=""; gpuname="GPU"; gpuflow=0
for d in /sys/class/drm/card*/device; do
  if [ -r "$d/gpu_busy_percent" ]; then gpudir="$d"; break; fi
done
if [ -n "$gpudir" ]; then
  case "$(cat "$gpudir/vendor" 2>/dev/null)" in
    0x1002) gpuname="AMD";;
    0x10de) gpuname="NVIDIA";;
    0x8086) gpuname="Intel";;
  esac
  gpuflow=1
elif command -v nvidia-smi >/dev/null 2>&1; then
  gpuname="NVIDIA"; gpuflow=2
fi
first=1
while :; do
  if [ "$first" = 1 ]; then sleep 0.5; first=0; else sleep 2; fi
  read -r _ u n s i w irq sirq st _ < /proc/stat
  t=$((u+n+s+i+w+irq+sirq+st)); idl=$((i+w))
  dt=$((t-pt)); di=$((idl-pi)); cpu=0
  [ "$dt" -gt 0 ] && cpu=$(( (100*(dt-di))/dt ))
  read -r mem memused memtotal <<<"$(awk '/^MemTotal:/ {t=$2} /^MemAvailable:/ {a=$2} END {if (t>0) printf "%d %d %d", (100*(t-a)/t), (t-a), t; else print "0 0 0"}' /proc/meminfo)"
  printf 'STAT %s %s %s %s\\n' "$cpu" "$mem" "$memused" "$memtotal"
  gbusy=0; gvru=0; gvrt=0; gtemp=-1
  if [ "$gpuflow" = 1 ]; then
    gbusy=$(cat "$gpudir/gpu_busy_percent" 2>/dev/null || echo 0)
    gvru=$(cat "$gpudir/mem_info_vram_used" 2>/dev/null || echo 0)
    gvrt=$(cat "$gpudir/mem_info_vram_total" 2>/dev/null || echo 0)
    for h in "$gpudir"/hwmon/hwmon*/temp1_input; do
      if [ -r "$h" ]; then gtemp=$(( $(cat "$h" 2>/dev/null || echo 0) / 1000 )); break; fi
    done
  elif [ "$gpuflow" = 2 ]; then
    gbusy=$(nvidia-smi --query-gpu=utilization.gpu --format=csv,noheader,nounits 2>/dev/null | head -1)
    [ -n "$gbusy" ] || gbusy=0
    gtemp=$(nvidia-smi --query-gpu=temperature.gpu --format=csv,noheader,nounits 2>/dev/null | head -1)
    [ -n "$gtemp" ] || gtemp=-1
  fi
  printf 'GPU %s %s %s %s %s %s\\n' "$gpuflow" "$gbusy" "$gvru" "$gvrt" "$gtemp" "$gpuname"
  pt=$t; pi=$idl
done
`;
