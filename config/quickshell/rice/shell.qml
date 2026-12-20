import QtQuick
import Quickshell
import Quickshell.Io

// Shell do rice (Quickshell): barra, launcher, clipboard, menu de energia,
// OSD de volume, notificações (toasts + central) e tema.
// Config nomeada: `qs -c rice` (esta pasta é ~/.config/quickshell/rice).
// Ajustes visuais: Config.js. Cores: Theme.js (gerado pelo matugen).
ShellRoot {
    id: root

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

    // ----- Barra (uma por monitor) -----
    Variants {
        model: Quickshell.screens
        delegate: Bar {
            required property var modelData
            screen: modelData
            unreadCount: notifications.unread
            onLauncherRequested: launcher.toggle()
            onPowerMenuRequested: powerMenu.toggle()
            onNotificationsRequested: notificationCenter.toggle()
        }
    }

    // ----- Janelas/overlays -----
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
