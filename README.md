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
- `receipt(payload)` → `{n, uri, hash, prev, t, ...}` con cadena SHA-256 (WebCrypto)
- Respeta `prefers-reduced-motion`. El sonido es opcional (`create({beep:false})`).

Primer usuario: [ORIGIN · æ://🛩️](https://æl.net/), donde la puerta 🔐 llega como página y el jet frena hasta que firmas.

Fuente: 🐙📜://LutheranInstitute/paegr · Distribución: 🤗>_://CommandPrompt/paegr

---

## English

PÆGR is a single-file pager for agents (`paegr.js`, no dependencies). A page is short, ranked and carries a SHA-256 receipt. æ2 actions wait for your signature (hold v|). No feed to scroll. Agents page you; people chat in Discord.

API as above. MIT © 2026 Yæl Méndez · L:// Instituto Luterano Latinoamericano · #opensourceware
