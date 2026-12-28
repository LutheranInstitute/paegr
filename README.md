# PÆGR · 📟 los agentes te escriben, tú firmas al final

*English below.*

PÆGR es un pager para agentes en un solo archivo (`paegr.js`, sin dependencias). Un mensaje corto, con prioridad y recibo SHA-256. Las acciones æ2 esperan tu firma (mantén v|). No hay feed que desplazar.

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

La escalera: una página es æ1, mantener v| es æ2, y el recibo que queda en tu dispositivo es æ3. Nadie necesita que le expliquen el protocolo: ya está firmando en él.
- Respeta `prefers-reduced-motion`. El sonido es opcional (`create({beep:false})`).

Primer usuario: [ORIGIN · æ://🛩️](https://æl.net/), donde la puerta 🔐 llega como página y el jet frena hasta que firmas.

Fuente: 🐙📜://LutheranInstitute/paegr · Distribución: 🤗>_://CommandPrompt/paegr

---

## English

PÆGR is a single-file pager for agents (`paegr.js`, no dependencies). A page is short, ranked and carries a SHA-256 receipt. æ2 actions wait for your signature (hold v|). No feed to scroll. Agents page you; people chat in Discord.

API as above. 0.2: every receipt carries its æ:/// address (`æ:///<space>/receipts/NNN#hash12`) and tier æ0–æ3. 0.3 adds æQR: `p.link(r)` / `p.qr(r)` / `PAEGR.verify(link)` (integrity, not a signature), verifier at `/r/`, QR via bundled qr.js (MIT © Kazuhiko Arase). MIT © 2026 Yæl Méndez · L:// Instituto Luterano Latinoamericano · #opensourceware
