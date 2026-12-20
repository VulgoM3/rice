import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Services.Notifications
import "Config.js" as Config

// Gerencia notificações recebidas via org.freedesktop.Notifications:
// histórico (para a central), toasts ativos e modo "não perturbar".
Item {
    id: root
    visible: false

    property var toasts: []
    property var history: []
    property int unread: 0
    property bool dnd: false
    property int nextEntryId: 0

    property NotificationServer server: NotificationServer {
        keepOnReload: true
        bodySupported: true
        bodyMarkupSupported: true
        actionsSupported: true
        imageSupported: true
        onNotification: (n) => root.add(n)
    }

    // Guarda uma cópia dos textos: o objeto Notification pode ser invalidado
    // quando o toast expira (n.expire()), mas o histórico deve continuar legível.
    function snapshot(n) {
        root.nextEntryId += 1;
        return {
            id: root.nextEntryId,
            notif: n,
            appName: (n && n.appName) ? ("" + n.appName) : "",
            summary: (n && n.summary) ? ("" + n.summary) : "",
            body: (n && n.body) ? ("" + n.body) : "",
            urgency: n ? n.urgency : 0,
            appIcon: (n && n.appIcon) ? ("" + n.appIcon) : "",
            desktopEntry: (n && n.desktopEntry) ? ("" + n.desktopEntry) : ""
        };
    }

    function add(n) {
        n.tracked = true;
        n.closed.connect(function(reason) {
            root.removeToast(n);
        });

        var h = [snapshot(n)].concat(root.history);
        if (h.length > Config.notificationHistoryMax)
            h = h.slice(0, Config.notificationHistoryMax);
        root.history = h;
        root.unread += 1;

        if (!root.dnd) {
            var t = root.toasts.slice();
            t.push(n);
            while (t.length > Config.notificationMaxToasts)
                t.shift();
            root.toasts = t;
        }
    }

    function without(arr, n) {
        return arr.filter(function(x) { return x !== n; });
    }

    function removeToast(n) {
        if (root.toasts.indexOf(n) >= 0)
            root.toasts = without(root.toasts, n);
    }

    // timeout do toast: tira da tela mas mantém no histórico
    function expireToast(n) {
        removeToast(n);
        try { n.expire(); } catch (e) {}
    }

    // botão fechar / clique no toast
    function dismissToast(n) {
        removeToast(n);
        try { n.dismiss(); } catch (e) {}
    }

    function entryNotif(entry) {
        return entry && entry.notif ? entry.notif : entry;
    }

    function removeFromHistory(entry) {
        var n = entryNotif(entry);
        if (n) removeToast(n);
        // modelData do ListView é uma cópia do objeto: remove pelo id estável.
        if (entry && entry.id !== undefined) {
            var id = entry.id;
            root.history = root.history.filter(function(x) { return !x || x.id !== id; });
        } else if (root.history.indexOf(entry) >= 0) {
            root.history = without(root.history, entry);
        }
        try { if (n) n.dismiss(); } catch (e) {}
    }

    function clearHistory() {
        var h = root.history;
        root.history = [];
        root.toasts = [];
        root.unread = 0;
        for (var i = 0; i < h.length; i++) {
            var n = entryNotif(h[i]);
            try { if (n) n.dismiss(); } catch (e) {}
        }
    }

    function markRead() {
        root.unread = 0;
    }

    IpcHandler {
        target: "notifications"
        function clear(): void { root.clearHistory(); }
        function markRead(): void { root.markRead(); }
        function toggleDnd(): void { root.dnd = !root.dnd; }
        function setDnd(v: bool): void { root.dnd = v; }
    }
}
