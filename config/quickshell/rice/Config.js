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

// ----- Polling de sistema (rede/bluetooth) e stats -----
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

var statsScript = `
read -r _ u n s i w irq sirq st _ < /proc/stat
pt=$((u+n+s+i+w+irq+sirq+st)); pi=$((i+w))
while :; do
  sleep 2
  read -r _ u n s i w irq sirq st _ < /proc/stat
  t=$((u+n+s+i+w+irq+sirq+st)); idl=$((i+w))
  dt=$((t-pt)); di=$((idl-pi)); cpu=0
  [ "$dt" -gt 0 ] && cpu=$(( (100*(dt-di))/dt ))
  mem=$(awk '/^MemTotal:/ {t=$2} /^MemAvailable:/ {a=$2} END {printf "%d", (t>0)?(100*(t-a)/t):0}' /proc/meminfo)
  printf 'STAT %s %s\\n' "$cpu" "$mem"
  pt=$t; pi=$idl
done
`;
