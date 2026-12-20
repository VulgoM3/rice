import QtQuick
import Quickshell
import Quickshell.Io
import "Config.js" as Config

// Shell do rice (Quickshell): barra, painel do relógio (mídia + sistema),
// launcher, clipboard, menu de energia, OSD de volume, notificações e tema.
// Config nomeada: `qs -c rice` (esta pasta é ~/.config/quickshell/rice).
// Ajustes visuais: Config.js. Cores: Theme.js (gerado pelo matugen).
ShellRoot {
    id: root

    // Quando o Waybar está rodando (barra alternativa), a barra do Quickshell
    // fica oculta para não sobrepor — os painéis (dashboard, launcher etc.)
    // continuam funcionando normalmente.
    property bool waybarActive: true

    // ----- Tema -----
    IpcHandler {
        target: "theme"
        // Recarrega o shell para reler Theme.js (gerado pelo matugen).
        // Recarga "soft": atualiza cores sem recriar tudo (mais leve que a hard).
        function reload(): string {
            Quickshell.reload(false);
            return "reloading";
        }
    }

    // ----- Notificações (servidor + histórico + toasts + central) -----
    NotificationManager {
        id: notifications
    }

    // ----- Detecção do Waybar (barra alternativa) -----
    Process {
        id: barDetect
        command: ["bash", "-c", Config.barDetectScript]
        stdout: SplitParser {
            onRead: (line) => {
                var v = ("" + line).trim();
                if (v === "waybar" || v === "none") root.waybarActive = (v === "waybar");
            }
        }
    }
    Component.onCompleted: barDetect.running = true

    // ----- Barra (uma por monitor; omitida quando o Waybar está ativo) -----
    Variants {
        model: (Config.hideBarWhenWaybarRunning && root.waybarActive) ? [] : Quickshell.screens
        delegate: Bar {
            required property var modelData
            screen: modelData
            unreadCount: notifications.unread
            onLauncherRequested: launcher.toggle()
            onPowerMenuRequested: powerMenu.toggle()
            onNotificationsRequested: notificationCenter.toggle()
            onDashboardRequested: dashboard.toggle()
        }
    }

    // ----- Janelas/overlays -----
    Dashboard {
        id: dashboard
    }

    Launcher {
        id: launcher
    }

    Clipboard {
        id: clipboard
    }

    PowerMenu {
        id: powerMenu
    }

    Osd {
        id: osd
    }

    NotificationToasts {
        manager: notifications
    }

    NotificationCenter {
        id: notificationCenter
        manager: notifications
    }
}
