// paegr.js 0.4 glue vs tests/vectors.json, with the WASM core and with the JS fallback.
// Uso: node tests/node-glue.mjs  (sin dependencias; sirve paegr_core.wasm en 127.0.0.1)
import fs from "node:fs"; import vm from "node:vm"; import http from "node:http";
const dir = new URL("../", import.meta.url);
const V = JSON.parse(fs.readFileSync(new URL("tests/vectors.json", dir)));
const wasm = fs.readFileSync(new URL("paegr_core.wasm", dir));
const srv = http.createServer((q, r) => { r.writeHead(200, { "content-type": "application/wasm" }); r.end(wasm); });
await new Promise((ok) => srv.listen(0, "127.0.0.1", ok));
const URL_ = `http://127.0.0.1:${srv.address().port}/paegr_core.wasm`;
function load(useWasm) {
  const el = () => ({ className: "", setAttribute() {}, appendChild() {}, querySelector: () => ({ style: {}, textContent: "", hidden: false }), dispatchEvent() {}, style: {} });
  const RealDate = Date; class FDate extends RealDate { constructor(...a) { super(...(a.length ? a : [V.t])); } }
  const win = { crypto: globalThis.crypto, TextEncoder, TextDecoder, btoa, atob, URL, Date: FDate, setTimeout, clearTimeout, CustomEvent: class {},
    fetch, WebAssembly: useWasm ? WebAssembly : undefined, PAEGR_WASM: URL_, JSON, Object, Math, String, Uint8Array, Promise, console,
    document: { getElementById: () => null, createElement: el, head: { appendChild() {} }, body: { appendChild() {} } } };
  win.window = win; win.globalThis = win;
  vm.runInNewContext(fs.readFileSync(new URL("paegr.js", dir), "utf8"), win);
  return win.PAEGR;
}
let fails = 0, n = 0; const ck = (c, m) => { n++; if (!c) { fails++; console.error("✗", m); } };
for (const useWasm of [true, false]) {
  const P = load(useWasm); await P.ready;
  ck(P.engine === (useWasm ? "wasm" : "js"), `engine ${P.engine}`);
  for (const c of V.cases.filter((c) => c.version === "0.3.0")) {
    const opts = { mount: { appendChild() {} }, beep: false }; if (c.space) opts.space = c.space; opts.genesis = c.genesis;
    const p = P.create(opts);
    for (const [i, pj] of c.payloads.entries()) {
      const r = await p.receipt(JSON.parse(pj)), e = c.receipts[i];
      const cc = JSON.parse(JSON.stringify(r)); delete cc.uri; delete cc.ae;
      ck(r.hash === e.hash && r.prev === e.prev && r.uri === e.uri && r.ae === e.ae && JSON.stringify(cc) === e.json, `${P.engine} ${c.space} #${i + 1}`);
    }
    ck(p.engine === (useWasm ? "wasm" : "js"), `chain engine ${p.engine}`);
    const r1 = p.receipts[1]; ck((await P.verify(p.link(r1))).ok === true, "verify ok");
    ck((await P.verify(p.link(Object.assign({}, r1, { authority: "x" })))).ok === false, "verify tamper");
    const k = p.core; k.push({ tier: "info", msg: "a" }); k.push({ tier: "no", msg: "b" }); k.push({ tier: "ae2", msg: "c" });
    ck([k.next().msg, k.next().msg, k.next().msg].join("") === "bca" && k.next() === null && k.length === 0, "queue order");
    ck(k.sign(0.5) === "idle", "gate idle"); k.ask(); ck(k.sign(0.5) === "holding" && k.release() === "idle" && k.sign(1) === "signed" && k.refuse() === "signed", "gate sign");
    k.ask(); ck(k.refuse() === "refused", "gate refuse");
  }
}
srv.close();
console.log(fails ? `FAIL ${fails}/${n}` : `ok ${n} checks (wasm + js fallback, byte-identical to vectors)`); process.exit(fails ? 1 : 0);
