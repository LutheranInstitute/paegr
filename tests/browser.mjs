// Headless browser test: página → firma (mantener v|) → recibo, con WASM y sin WebAssembly, y sin JS.
// Uso: node tests/browser.mjs [carpeta-capturas]   (requiere `playwright` + chromium; solo para CI/local)
import fs from "node:fs"; import http from "node:http"; import path from "node:path";
import { chromium } from "playwright";
const root = path.resolve(path.dirname(new URL(import.meta.url).pathname), "..");
const shots = process.argv[2];
const TYPES = { ".html": "text/html; charset=utf-8", ".js": "text/javascript; charset=utf-8", ".wasm": "application/wasm", ".json": "application/json" };
const srv = http.createServer((q, r) => {
  let f = decodeURIComponent(new URL(q.url, "http://x").pathname); if (f.endsWith("/")) f += "index.html";
  const fp = path.join(root, f); if (!fp.startsWith(root) || !fs.existsSync(fp)) { r.writeHead(404); return r.end(); }
  r.writeHead(200, { "content-type": TYPES[path.extname(fp)] || "application/octet-stream" }); fs.createReadStream(fp).pipe(r);
});
await new Promise((ok) => srv.listen(0, "127.0.0.1", ok));
const ORIGIN = `http://127.0.0.1:${srv.address().port}`;
const browser = await chromium.launch();
let fails = 0; const ck = (c, m) => { console.log(c ? "✓" : "✗", m); if (!c) fails++; };
async function run(mode) {
  const ctx = await browser.newContext({ viewport: { width: 390, height: 693 }, javaScriptEnabled: mode !== "nojs" });
  if (mode === "nowasm") await ctx.addInitScript(() => { delete window.WebAssembly; });
  const reqs = []; ctx.on("request", (q) => reqs.push(q.url()));
  const page = await ctx.newPage(); const errs = []; page.on("pageerror", (e) => errs.push(String(e)));
  await page.goto(ORIGIN + "/");
  if (mode === "nojs") {
    ck(await page.locator(".nojs-only").isVisible(), "nojs: texto visible sin JS");
    ck(!(await page.locator("#hold").isVisible()), "nojs: controles ocultos sin JS");
  } else {
    const eng = await page.evaluate(() => PAEGR.ready);
    ck(eng === (mode === "wasm" ? "wasm" : "js"), `${mode}: engine = ${eng}`);
    await page.click("#ae2");
    const b = await page.locator("#hold").boundingBox();
    ck(b.height >= 44 && b.width >= 44, `${mode}: tap v| ≥44px (${Math.round(b.width)}×${Math.round(b.height)})`);
    await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2); await page.mouse.down(); await page.waitForTimeout(1300); await page.mouse.up();
    await page.waitForSelector("#log li a");
    const txt = await page.textContent("#log li a");
    ck(/^æ:\/\/\/paegr\/receipts\/001#[0-9a-f]{12} · æ2$/.test(txt), `${mode}: recibo ${txt}`);
    const v = await page.evaluate(async () => { const a = document.querySelector("#log li a").href; const r = await PAEGR.verify(a); return { ok: r.ok, auth: r.receipt.authority, eng: P.engine }; });
    ck(v.ok && v.auth === "principal · human hold", `${mode}: verify(link) íntegro`); ck(v.eng === (mode === "wasm" ? "wasm" : "js"), `${mode}: cadena firmada por motor ${v.eng}`);
    const href = await page.getAttribute("#log li a", "href");
    const p2 = await ctx.newPage(); await p2.goto(ORIGIN + "/r/" + href.slice(href.indexOf("#"))); // verificador local, mismo #fragmento await p2.waitForFunction(() => document.getElementById("st").textContent !== "…");
    ck((await p2.textContent("#st")).includes("íntegro"), `${mode}: /r/ verificador ✓`); await p2.close();
    if (shots) {
      await page.screenshot({ path: `${shots}/${mode}-9x16.png` });
      await page.setViewportSize({ width: 1280, height: 720 }); await page.screenshot({ path: `${shots}/${mode}-16x9.png` });
    }
    ck(errs.length === 0, `${mode}: sin errores de página ${errs.join(" ")}`);
  }
  const foreign = reqs.filter((u) => !u.startsWith(ORIGIN));
  ck(foreign.length === 0, `${mode}: 0 peticiones a otros orígenes (${reqs.length} total) ${foreign.join(" ")}`);
  const gotWasm = reqs.some((u) => u.endsWith("/paegr_core.wasm"));
  ck(gotWasm === (mode === "wasm"), `${mode}: paegr_core.wasm ${gotWasm ? "cargado" : "no pedido"}`);
  await ctx.close();
}
for (const m of ["wasm", "nowasm", "nojs"]) await run(m);
await browser.close(); srv.close();
console.log(fails ? `FAIL ${fails}` : "ok browser"); process.exit(fails ? 1 : 0);
