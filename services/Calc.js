.pragma library

// A small, safe calculator for the launcher (no eval).
// + - * / % ^ ! ( ), × ÷, implicit "2pi", functions and constants below.

var FUN = {
    sqrt: Math.sqrt, cbrt: Math.cbrt, abs: Math.abs, exp: Math.exp,
    ln: Math.log, log: Math.log10, log2: Math.log2, log10: Math.log10,
    sin: Math.sin, cos: Math.cos, tan: Math.tan, asin: Math.asin, acos: Math.acos, atan: Math.atan,
    sinh: Math.sinh, cosh: Math.cosh, tanh: Math.tanh,
    round: Math.round, floor: Math.floor, ceil: Math.ceil,
    min: Math.min, max: Math.max, pow: Math.pow, hypot: Math.hypot
};
var CONST = { pi: Math.PI, "π": Math.PI, tau: 2 * Math.PI, e: Math.E, phi: (1 + Math.sqrt(5)) / 2 };

function tokens(src) {
    var s = src.replace(/×/g, "*").replace(/÷/g, "/").replace(/,(?=\d{3}\b)/g, "").replace(/\*\*/g, "^");
    var out = [], i = 0;
    while (i < s.length) {
        var c = s[i];
        if (/\s/.test(c)) { i++; continue; }
        var m = /^(\d+\.?\d*|\.\d+)(e[+-]?\d+)?/i.exec(s.slice(i));
        if (m) { out.push({ t: "n", v: parseFloat(m[0]) }); i += m[0].length; continue; }
        m = /^[a-zπ][a-z0-9]*/i.exec(s.slice(i));
        if (m) { out.push({ t: "id", v: m[0].toLowerCase() }); i += m[0].length; continue; }
        if ("+-*/%^!(),".indexOf(c) >= 0) { out.push({ t: c }); i++; continue; }
        return null;
    }
    return out;
}

function evaluate(src) {
    var tk = tokens(src);
    if (!tk || !tk.length)
        return null;
    var p = 0;
    function peek() { return tk[p] ? tk[p].t : null; }
    function take(t) { if (peek() === t) { p++; return true; } return false; }
    function fact(n) {
        if (n < 0 || n !== Math.floor(n) || n > 170) throw "fact";
        var r = 1;
        for (var k = 2; k <= n; k++) r *= k;
        return r;
    }
    function primary() {
        var t = tk[p];
        if (!t) throw "end";
        if (t.t === "n") { p++; return t.v; }
        if (t.t === "(") { p++; var v = expr(); if (!take(")")) throw ")"; return v; }
        if (t.t === "id") {
            p++;
            if (FUN[t.v] && peek() === "(") {
                p++;
                var args = [expr()];
                while (take(",")) args.push(expr());
                if (!take(")")) throw ")";
                return FUN[t.v].apply(null, args);
            }
            if (CONST[t.v] !== undefined) return CONST[t.v];
            throw "name";
        }
        throw "token";
    }
    function postfix() {
        var v = primary();
        while (peek() === "!") { p++; v = fact(v); }
        return v;
    }
    function power() {
        var b = postfix();
        if (take("^")) return Math.pow(b, unary());
        return b;
    }
    function unary() {
        if (take("-")) return -unary();
        if (take("+")) return unary();
        return power();
    }
    function term() {
        var v = unary();
        for (;;) {
            if (take("*")) v *= unary();
            else if (take("/")) v /= unary();
            else if (take("%")) v %= unary();
            // implicit multiplication: 2pi, 3(4), (2)(3)
            else if (peek() === "(" || peek() === "id" || (peek() === "n" && tk[p - 1] && tk[p - 1].t === ")")) v *= unary();
            else return v;
        }
    }
    function expr() {
        var v = term();
        for (;;) {
            if (take("+")) v += term();
            else if (take("-")) v -= term();
            else return v;
        }
    }
    try {
        var r = expr();
        return p === tk.length && typeof r === "number" ? r : null;
    } catch (e) {
        return null;
    }
}

// 12 significant digits, no float noise; `plain` skips the thin spaces
function format(v, plain) {
    if (v === null || v === undefined) return "";
    var r = Number(v.toPrecision(12));
    if (Math.abs(r) >= 1e15 || (Math.abs(r) < 1e-6 && r !== 0))
        return r.toExponential(6).replace(/\.?0+e/, "e");
    var s = String(r);
    if (plain) return s;
    var parts = s.split(".");
    parts[0] = parts[0].replace(/\B(?=(\d{3})+(?!\d))/g, " ");
    return parts.join(".");
}
