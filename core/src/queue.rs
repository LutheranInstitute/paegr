//! Priority page queue and the hold-to-sign gate (v|).
use alloc::collections::VecDeque;
use alloc::string::String;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier { Info = 0, Ae2 = 1, No = 2 }

impl Tier {
    /// Same names as `page({tier})`; anything unknown is `info`.
    pub fn parse(s: &str) -> Tier { match s { "ae2" => Tier::Ae2, "no" => Tier::No, _ => Tier::Info } }
    pub fn from_code(c: u32) -> Tier { match c { 1 => Tier::Ae2, 2 => Tier::No, _ => Tier::Info } }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page { pub id: u32, pub tier: Tier, pub body: String }

/// Highest tier first (`no` > `ae2` > `info`), FIFO inside a tier. One page at a time, no feed.
#[derive(Default)]
pub struct Queue { lanes: [VecDeque<Page>; 3], next_id: u32 }

impl Queue {
    pub fn new() -> Queue { Queue::default() }
    pub fn push(&mut self, tier: Tier, body: &str) -> u32 {
        self.next_id += 1;
        self.lanes[tier as usize].push_back(Page { id: self.next_id, tier, body: String::from(body) });
        self.next_id
    }
    pub fn pop(&mut self) -> Option<Page> { self.lanes.iter_mut().rev().find_map(|l| l.pop_front()) }
    pub fn peek(&self) -> Option<&Page> { self.lanes.iter().rev().find_map(|l| l.front()) }
    pub fn len(&self) -> usize { self.lanes.iter().map(|l| l.len()).sum() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn clear(&mut self) { for l in self.lanes.iter_mut() { l.clear(); } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GateState { Idle = 0, Holding = 1, Signed = 2, Refused = 3 }

/// An æ2 page waits for the human: progress 0..1000 (‰); reaching 1000 signs, release before resets,
/// `refuse` declines. Only a signed or refused gate is final.
#[derive(Default)]
pub struct Gate { asked: bool, permille: u32, done: Option<GateState> }

impl Gate {
    pub fn new() -> Gate { Gate::default() }
    pub fn ask(&mut self) { *self = Gate { asked: true, permille: 0, done: None }; }
    pub fn sign(&mut self, permille: u32) -> GateState {
        if let Some(d) = self.done { return d; }
        if !self.asked { return GateState::Idle; }
        self.permille = permille.min(1000);
        if self.permille >= 1000 { self.done = Some(GateState::Signed); return GateState::Signed; }
        GateState::Holding
    }
    pub fn release(&mut self) -> GateState { if self.done.is_none() { self.permille = 0; } self.state() }
    pub fn refuse(&mut self) -> GateState {
        if self.asked && self.done.is_none() { self.done = Some(GateState::Refused); }
        self.state()
    }
    pub fn permille(&self) -> u32 { self.permille }
    pub fn state(&self) -> GateState {
        match (self.done, self.asked, self.permille) { (Some(d), _, _) => d, (None, false, _) => GateState::Idle, (None, true, 0) => GateState::Idle, _ => GateState::Holding }
    }
}

#[cfg(test)]
mod t {
    use super::*;
    #[test]
    fn priority_fifo() {
        let mut q = Queue::new();
        q.push(Tier::Info, "a"); q.push(Tier::Ae2, "b"); q.push(Tier::Info, "c"); q.push(Tier::No, "d"); q.push(Tier::Ae2, "e");
        let order: alloc::vec::Vec<_> = core::iter::from_fn(|| q.pop().map(|p| p.body)).collect();
        assert_eq!(order, ["d", "b", "e", "a", "c"]);
        assert!(q.is_empty()); assert_eq!(Tier::parse("ae2"), Tier::Ae2); assert_eq!(Tier::parse("x"), Tier::Info);
    }
    #[test]
    fn gate() {
        let mut g = Gate::new();
        assert_eq!(g.sign(500), GateState::Idle);
        g.ask(); assert_eq!(g.sign(500), GateState::Holding);
        assert_eq!(g.release(), GateState::Idle); assert_eq!(g.permille(), 0);
        assert_eq!(g.sign(1200), GateState::Signed); assert_eq!(g.refuse(), GateState::Signed);
        g.ask(); assert_eq!(g.refuse(), GateState::Refused); assert_eq!(g.sign(1000), GateState::Refused);
    }
}
