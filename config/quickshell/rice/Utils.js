// Funções auxiliares do shell (sem estado).
.pragma library

// "#rrggbb" (+ alpha 0..1) -> Qt.rgba(...)
// (QML não aceita string "rgba(r,g,b,a)" com alpha fracionário)
function alpha(hex, a) {
    var h = ("" + hex).replace("#", "");
    if (h.length === 3)
        h = h[0] + h[0] + h[1] + h[1] + h[2] + h[2];
    var r = parseInt(h.substring(0, 2), 16) / 255;
    var g = parseInt(h.substring(2, 4), 16) / 255;
    var b = parseInt(h.substring(4, 6), 16) / 255;
    return Qt.rgba(r, g, b, Math.max(0, Math.min(1, a)));
}

function clamp(v, lo, hi) {
    return Math.max(lo, Math.min(hi, v));
}

// Score de busca (0 = não bate). Prioriza prefixo, substring e subsequência.
function fuzzyScore(query, text) {
    if (!query) return 1;
    var q = query.toLowerCase();
    var t = ("" + text).toLowerCase();
    var idx = t.indexOf(q);
    if (idx === 0) return 1000 - Math.min(t.length, 200);
    if (idx > 0) return 700 - Math.min(idx, 200);
    var qi = 0, sc = 0, streak = 0;
    for (var i = 0; i < t.length && qi < q.length; i++) {
        if (t[i] === q[qi]) {
            qi++;
            streak++;
            sc += 8 + streak * 2;
            if (i === 0) sc += 12;
        } else {
            streak = 0;
        }
    }
    return qi === q.length ? sc : 0;
}

// Nome de arquivo seguro para comparações simples
function baseName(path) {
    var s = "" + path;
    var i = s.lastIndexOf("/");
    return i >= 0 ? s.substring(i + 1) : s;
}
