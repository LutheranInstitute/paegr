# Cambios · Changelog

## 0.4.0 · væwport core (2026-12-29)
- Núcleo en Rust (`core/`, crate `paegr-core`, sin dependencias, `no_std` + `alloc`): cola con prioridad (`no` > `ae2` > `info`, FIFO), compuerta v| (firmar / soltar / rechazar) y cadena de recibos SHA-256.
- `paegr_core.wasm` (wasm32-unknown-unknown, wasm plano + glue JS escrito a mano; sin wasm-bindgen, bundler ni CDN), cargado desde el mismo origen que `paegr.js`. Respaldo automático a JS si no hay WebAssembly o falla la carga.
- Recibos byte a byte idénticos a paegr.js 0.1.0 y 0.3.0 (`tests/vectors.json`, 40 recibos con unicode, claves índice, números JS, anidados).
- API sin cambios; añadidos: `PAEGR.ready`, `PAEGR.engine`, `p.engine`, `p.core`. Con WASM, `verify()` funciona también sin WebCrypto (contextos no seguros).
- `index.html`: se lee sin JS, diseño 9:16 y 16:9, `prefers-reduced-motion`, toques ≥44 px; mantener v| igual.
- CI (`.github/workflows/core.yml`): cargo test, chequeo no_std, reconstrucción reproducible del `.wasm`, vectores vs JS, prueba headless (WASM, sin WebAssembly, sin JS, 0 peticiones a otros orígenes).

## 0.3.0 · æQR
- Recibos como enlace de verificación + QR (`qr.js`, MIT © Kazuhiko Arase); verificador en `/r/`.

## 0.2.0 · æ:/// 
- Cada recibo lleva su dirección `æ:///<space>/receipts/NNN#hash12` y su nivel æ0–æ3.

## 0.1.0
- Primer pager: `page`, `sign`, `clear`, `receipt` con cadena SHA-256.
