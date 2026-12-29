//! Plain C-ABI exports for `wasm32-unknown-unknown` (no wasm-bindgen). The JS glue in
//! `paegr.js` writes UTF-8 into memory from `pg_alloc`, calls, and reads `pg_out_ptr/len`.
#![allow(clippy::missing_safety_doc)]
use crate::{Chain, Gate, Queue, Tier};
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::UnsafeCell;

struct St { chains: Vec<Option<Chain>>, queues: Vec<Option<Queue>>, gates: Vec<Option<Gate>>, out: String }
struct Cell(UnsafeCell<St>);
unsafe impl Sync for Cell {} // wasm32-unknown-unknown is single-threaded
static S: Cell = Cell(UnsafeCell::new(St { chains: Vec::new(), queues: Vec::new(), gates: Vec::new(), out: String::new() }));
fn st() -> &'static mut St { unsafe { &mut *S.0.get() } }

unsafe fn s<'a>(p: *const u8, l: usize) -> &'a str {
    if l == 0 { return ""; }
    core::str::from_utf8(core::slice::from_raw_parts(p, l)).unwrap_or("")
}
fn put<T>(v: &mut Vec<Option<T>>, x: T) -> u32 { v.push(Some(x)); v.len() as u32 }
fn get<T>(v: &mut [Option<T>], id: u32) -> Option<&mut T> { v.get_mut((id as usize).wrapping_sub(1))?.as_mut() }
fn out(x: &str) -> i32 { let o = &mut st().out; o.clear(); o.push_str(x); 0 }

#[no_mangle] pub extern "C" fn pg_alloc(len: usize) -> *mut u8 { let mut v = Vec::<u8>::with_capacity(len.max(1)); let p = v.as_mut_ptr(); core::mem::forget(v); p }
#[no_mangle] pub unsafe extern "C" fn pg_free(p: *mut u8, len: usize) { drop(Vec::from_raw_parts(p, 0, len.max(1))); }
#[no_mangle] pub extern "C" fn pg_out_ptr() -> *const u8 { st().out.as_ptr() }
#[no_mangle] pub extern "C" fn pg_out_len() -> usize { st().out.len() }
#[no_mangle] pub extern "C" fn pg_version() -> i32 { out(crate::VERSION) }
#[no_mangle] pub unsafe extern "C" fn pg_sha256(p: *const u8, l: usize) -> i32 {
    let h = crate::sha256::hex(if l == 0 { &[] } else { core::slice::from_raw_parts(p, l) }); out(&h)
}

#[no_mangle] pub unsafe extern "C" fn pg_chain_new(gp: *const u8, gl: usize, sp: *const u8, sl: usize, has_space: u32) -> u32 {
    let c = Chain::new(s(gp, gl), if has_space != 0 { Some(s(sp, sl)) } else { None }); put(&mut st().chains, c)
}
/// out = 64-hex hash followed by the receipt JSON. Returns 0, or -1 bad id, -2 bad payload.
#[no_mangle] pub unsafe extern "C" fn pg_chain_receipt(id: u32, tp: *const u8, tl: usize, pp: *const u8, pl: usize) -> i32 {
    let Some(c) = get(&mut st().chains, id) else { return -1 };
    match c.receipt(s(tp, tl), s(pp, pl)) {
        Ok(r) => { let o = &mut st().out; o.clear(); o.push_str(&r.hash); o.push_str(&r.json); 0 }
        Err(_) => -2,
    }
}
#[no_mangle] pub extern "C" fn pg_chain_head(id: u32) -> i32 { match get(&mut st().chains, id) { Some(c) => { let h = String::from(c.head()); out(&h) } None => -1 } }
#[no_mangle] pub extern "C" fn pg_chain_drop(id: u32) { if let Some(x) = st().chains.get_mut((id as usize).wrapping_sub(1)) { *x = None; } }

#[no_mangle] pub extern "C" fn pg_queue_new() -> u32 { put(&mut st().queues, Queue::new()) }
#[no_mangle] pub unsafe extern "C" fn pg_queue_push(id: u32, tier: u32, p: *const u8, l: usize) -> u32 {
    let body = s(p, l); get(&mut st().queues, id).map_or(0, |q| q.push(Tier::from_code(tier), body))
}
/// out = page body; returns its tier code (0 info, 1 ae2, 2 no) or -1 when empty.
#[no_mangle] pub extern "C" fn pg_queue_pop(id: u32) -> i32 {
    match get(&mut st().queues, id).and_then(|q| q.pop()) { Some(p) => { out(&p.body); p.tier as i32 } None => -1 }
}
#[no_mangle] pub extern "C" fn pg_queue_len(id: u32) -> u32 { get(&mut st().queues, id).map_or(0, |q| q.len() as u32) }

#[no_mangle] pub extern "C" fn pg_gate_new() -> u32 { put(&mut st().gates, Gate::new()) }
#[no_mangle] pub extern "C" fn pg_gate_ask(id: u32) { if let Some(g) = get(&mut st().gates, id) { g.ask() } }
#[no_mangle] pub extern "C" fn pg_gate_sign(id: u32, permille: u32) -> u32 { get(&mut st().gates, id).map_or(0, |g| g.sign(permille) as u32) }
#[no_mangle] pub extern "C" fn pg_gate_release(id: u32) -> u32 { get(&mut st().gates, id).map_or(0, |g| g.release() as u32) }
#[no_mangle] pub extern "C" fn pg_gate_refuse(id: u32) -> u32 { get(&mut st().gates, id).map_or(0, |g| g.refuse() as u32) }
