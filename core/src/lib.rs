//! PÆGR core · paegr-core 0.4.0 · MIT © 2026 Yæl Méndez · L:// Instituto Luterano Latinoamericano
//!
//! Los agentes te escriben; tú firmas al final. Agents page the human, the human signs last.
//!
//! * [`Chain`]: cadena de recibos SHA-256 byte a byte idéntica a `paegr.js` (0.1.0 y 0.3.0).
//!   El hash es `sha256(prev + "|" + JSON)`, donde JSON es exactamente lo que daría
//!   `JSON.stringify(r)` en JS (orden de inserción, claves índice primero).
//! * [`Queue`]: cola de páginas con prioridad (`no` > `ae2` > `info`, FIFO dentro de cada nivel).
//! * [`Gate`]: firma por mantener pulsado (v|) o rechazo.
//!
//! Solo usa `core` + `alloc`: compila sin `std` (`--no-default-features`).
#![cfg_attr(not(feature = "std"), no_std)]
extern crate alloc;

pub mod json;
pub mod sha256;
mod queue;
pub use queue::{Gate, GateState, Page, Queue, Tier};

use alloc::string::String;
use alloc::vec::Vec;

pub const VERSION: &str = "0.4.0";

/// Receipt chain. `space = None` reproduces the 0.1.0 shape `{n, t, ...payload, prev}`;
/// `Some(space)` the 0.2/0.3 shape `{n, tier:"æ1", space, t, ...payload, prev}`.
pub struct Chain {
    head: String,
    count: u32,
    space: Option<String>,
}

/// One receipt as `paegr.js` hashed it.
pub struct Receipt {
    pub n: u32,
    pub prev: String,
    pub hash: String,
    /// The receipt JSON with `hash` set (what `JSON.stringify(r)` gives before `uri`/`ae`).
    pub json: String,
}

impl Chain {
    pub fn new(genesis: &str, space: Option<&str>) -> Chain {
        Chain { head: sha256::hex(genesis.as_bytes()), count: 0, space: space.map(String::from) }
    }
    pub fn head(&self) -> &str { &self.head }
    pub fn count(&self) -> u32 { self.count }

    /// `payload_json` must be `JSON.stringify(Object.assign({}, payload))`; `t` is `new Date().toISOString()`.
    pub fn receipt(&mut self, t: &str, payload_json: &str) -> Result<Receipt, json::Error> {
        let n = self.count + 1;
        let mut fields: Vec<(String, String)> = Vec::new();
        fields.push((json::quote("n"), json::uint(n)));
        if let Some(s) = &self.space {
            fields.push((json::quote("tier"), json::quote("æ1")));
            fields.push((json::quote("space"), json::quote(s)));
        }
        fields.push((json::quote("t"), json::quote(t)));
        for (k, v) in json::top_level(payload_json)? { json::set(&mut fields, k, v); }
        json::set(&mut fields, json::quote("prev"), json::quote(&self.head));
        let body = json::object(&fields);
        let mut pre = String::with_capacity(self.head.len() + 1 + body.len());
        pre.push_str(&self.head); pre.push('|'); pre.push_str(&body);
        let hash = sha256::hex(pre.as_bytes());
        json::set(&mut fields, json::quote("hash"), json::quote(&hash));
        let prev = core::mem::replace(&mut self.head, hash.clone());
        self.count = n;
        Ok(Receipt { n, prev, hash, json: json::object(&fields) })
    }
}

#[cfg(target_arch = "wasm32")]
mod wasm;
