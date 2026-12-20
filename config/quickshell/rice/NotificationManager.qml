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

    property NotificationServer server: NotificationServer {
        keepOnReload: true
        bodySupported: true
        bodyMarkupSupported: true
        actionsSupported: true
        imageSupported: true
        onNotification: (n) => root.add(n)
    }

    function add(n) {
        n.tracked = true;
        n.closed.connect(function(reason) {
            root.removeToast(n);
        });

        var h = [n].concat(root.history);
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

    function removeFromHistory(n) {
        removeToast(n);
        if (root.history.indexOf(n) >= 0)
            root.history = without(root.history, n);
        try { n.dismiss(); } catch (e) {}
    }

    function clearHistory() {
        var h = root.history;
        root.history = [];
        root.toasts = [];
        root.unread = 0;
        for (var i = 0; i < h.length; i++) {
            try { h[i].dismiss(); } catch (e) {}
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
