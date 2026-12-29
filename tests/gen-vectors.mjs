// Genera tests/vectors.json ejecutando la implementación JS de referencia en node.
// Uso: node tests/gen-vectors.mjs <paegr-0.1.0.js> <paegr-0.3.0.js>  (sin dependencias)
import fs from "node:fs"; import vm from "node:vm";
const T = "2026-12-29T08:00:00.000Z";
function load(file) {
  const el = () => ({ className: "", setAttribute() {}, appendChild() {}, querySelector: () => ({ style: {}, textContent: "", hidden: false }), dispatchEvent() {}, style: {} });
  const RealDate = Date; class FDate extends RealDate { constructor(...a) { super(...(a.length ? a : [T])); } }
  const win = { crypto: globalThis.crypto, TextEncoder, TextDecoder, btoa, atob, Date: FDate, setTimeout, clearTimeout, CustomEvent: class {},
    document: { getElementById: () => null, createElement: el, head: { appendChild() {} }, body: { appendChild() {} } } };
  win.window = win; win.globalThis = win;
  vm.runInNewContext(fs.readFileSync(file, "utf8"), win);
  return win.PAEGR;
}
const payloads = [
  {},
  { tier: "æ2", authority: "principal · human hold" },
  { note: "info", tier: "æ1" },
  { msg: "comillas \" barra \\ salto \n tab \t ctrl \u0001 \u001f sep \u2028 emoji 📟🛩️ ñ" },
  { nested: { b: 2, a: [1, "x", null, true, false, { z: 0 }] }, n2: 1e21, f: 0.1, neg: -0, big: 12345678901234567890, small: 1e-7 },
  { "10": "diez", "2": "dos", b: 1, a: 0, "01": "no-index" },
  { n: 99, t: "2000-01-01T00:00:00.000Z" },
  { space: "otro", prev: "x", hash: "y" },
  { u: undefined, keep: "ok", arr: [undefined, 1] },
  { "ключ": "значение", "😀": "cara", "": "vacío" },
];
const cases = [];
for (const [ver, file] of [["0.1.0", process.argv[2]], ["0.3.0", process.argv[3]]]) {
  for (const [space, genesis] of [[undefined, undefined], ["Origin Space!", "GENESIS·otro 🌱"]]) {
    const P = load(file); const opts = { mount: { appendChild() {} }, beep: false };
    if (space) opts.space = space; if (genesis) opts.genesis = genesis;
    const p = P.create(opts); const out = [];
    for (const pl of payloads) { const r = await p.receipt(pl); const c = JSON.parse(JSON.stringify(r)); delete c.uri; delete c.ae;
      out.push({ hash: r.hash, prev: r.prev, uri: r.uri, ae: r.ae ?? null, json: JSON.stringify(c) }); }
    cases.push({ version: ver, space: space ?? null, space_norm: p.space ?? null, genesis: genesis ?? "PÆGR · GENESIS · HUMAN://ROOT", t: T,
      payloads: payloads.map((x) => JSON.stringify(x)), receipts: out });
  }
}
fs.writeFileSync(new URL("./vectors.json", import.meta.url), JSON.stringify({ generated_by: "tests/gen-vectors.mjs", t: T, cases }, null, 1) + "\n");
console.log("cases", cases.length, "receipts", cases.reduce((a, c) => a + c.receipts.length, 0));
