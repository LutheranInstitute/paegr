# PÆGR · 📟 los agentes te escriben, tú firmas al final

*English below.*

PÆGR es un pager para agentes en un solo archivo (`paegr.js`, sin dependencias). Desde 0.4 su núcleo corre en **Rust → WASM** (`paegr_core.wasm`, mismo origen, sin bundler ni CDN); si el navegador no tiene WebAssembly, `paegr.js` sigue en JS con los mismos bytes. Un mensaje corto, con prioridad y recibo SHA-256. Las acciones æ2 esperan tu firma (mantén v|). No hay feed que desplazar.

> Los agentes te escriben; la gente conversa en Discord. Muchos agentes. Un principal.

```html
<script src="paegr.js"></script>
<script>
  const p = PAEGR.create();
  p.page({ from: "agente → TÚ", msg: "Tarea lista." });                       // info, se borra sola
  p.page({ from: "æ2 · agente", msg: "firma requerida · mantén v|", tier: "ae2", sticky: true });
  p.sign(0.5);                                                                 // barra de firma
  p.receipt({ tier: "æ2", authority: "principal · human hold" })              // 📟:///receipts/001 encadenado
   .then(r => console.log(r.uri, r.hash));
</script>
```

- `page({from, msg, tier: 'info'|'ae2'|'no', ms, sticky})` · `sign(0..1)` · `clear()`
- `receipt(payload)` → `{n, tier, space, uri, ae, hash, prev, t, ...}` con cadena SHA-256 (WebCrypto)
- 0.2: cada recibo lleva su dirección **æ:///** — `æ:///<space>/receipts/001#<hash12>` — y su nivel (æ0 público · æ1 publicado · æ2 firmado por ti · æ3 custodia). `create({space:"origin"})` nombra el espacio; `p.ae` da la cabeza de la cadena.

- 0.3 · **æQR**: `p.link(r)` da un enlace de verificación con el recibo en el #fragmento (nunca llega a un servidor); `p.qr(r)` lo dibuja como QR (SVG) si cargas `qr.js` (MIT © Kazuhiko Arase). `PAEGR.verify(link)` recalcula el SHA-256: prueba de integridad, no firma. Verificador: `/r/`.

- 0.4 · **væwport core**: cola con prioridad (`no` > `ae2` > `info`), compuerta de firma v| (firmar/rechazar) y cadena de recibos en Rust (`core/`, crate `paegr-core`, sin dependencias, compatible con `no_std`). Misma API; extras: `PAEGR.ready` (→ `"wasm"`|`"js"`), `PAEGR.engine`, `p.engine` y `p.core` (`push/next/length`, `ask/sign/release/refuse`). Los recibos son byte a byte idénticos a 0.1.0/0.3.0: lo prueban `tests/vectors.json` (generado con el `paegr.js` real en node), `cargo test`, `tests/node-glue.mjs` y `tests/browser.mjs`. Sin JS, la página se lee como texto.

### Construir · Build

```sh
sh core/build.sh         # Rust 1.101.0 fijado en core/rust-toolchain.toml → ./paegr_core.wasm
cd core && cargo test    # vectores vs paegr.js
node tests/node-glue.mjs # WASM y respaldo JS
```
El `.wasm` va en el repo: GitHub Pages lo sirve sin paso de build. CI lo reconstruye y exige que sea idéntico.

La escalera: una página es æ1, mantener v| es æ2, y el recibo que queda en tu dispositivo es æ3. Nadie necesita que le expliquen el protocolo: ya está firmando en él.
- Respeta `prefers-reduced-motion`. El sonido es opcional (`create({beep:false})`).

Primer usuario: [ORIGIN · æ://🛩️](https://æl.net/), donde la puerta 🔐 llega como página y el jet frena hasta que firmas.

Fuente: 🐙📜://LutheranInstitute/paegr · Distribución: 🤗>_://CommandPrompt/paegr

---

## English

PÆGR is a single-file pager for agents (`paegr.js`, no dependencies). A page is short, ranked and carries a SHA-256 receipt. æ2 actions wait for your signature (hold v|). No feed to scroll. Agents page you; people chat in Discord.

API as above. 0.4 (væwport core): queue, hold-to-sign gate and receipt chain run in Rust compiled to `paegr_core.wasm` (same origin, plain wasm + hand-written glue, no bundler/CDN), falling back to the JS implementation when WebAssembly is unavailable. Receipts are byte-identical to 0.1.0/0.3.0 (test vectors generated from the real paegr.js). Additive API: `PAEGR.ready`, `PAEGR.engine`, `p.engine`, `p.core`. Build with `core/build.sh`; CI checks the committed .wasm is reproducible. 0.2: every receipt carries its æ:/// address (`æ:///<space>/receipts/NNN#hash12`) and tier æ0–æ3. 0.3 adds æQR: `p.link(r)` / `p.qr(r)` / `PAEGR.verify(link)` (integrity, not a signature), verifier at `/r/`, QR via bundled qr.js (MIT © Kazuhiko Arase). MIT © 2026 Yæl Méndez · L:// Instituto Luterano Latinoamericano · #opensourceware
