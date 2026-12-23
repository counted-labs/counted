//! Backlog 0.141: how often the `mepoch` compare-and-swap of SPEC §15.8.2 collides when devices
//! drain offline queues into one project, and what a lost race costs. A seeded discrete-event model
//! of the drain as `queue_replay` and `write_fresh` run it, sized with this module's own entries,
//! ways, lists and deltas. Measurement only, not a gate:
//! `cargo test -p ui --lib mepoch_cas -- --ignored --nocapture`. Results in
//! docs/research/mepoch-cas-2026-12-14.md.

use super::*;
use crate::common::write_fresh::ATTEMPTS;
use crate::common::REQUEST_PACE_MS;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::time::Instant;

const SEED: u64 = 0x0141_c0a5_0000_0000;
const RUNS: u64 = 100;
// `RETRY_FIRST_MS` and `RETRY_MAX_MS` of common/app_layout.rs, private there.
const REPLAY_RETRY_FIRST_MS: f64 = 5_000.0;
const REPLAY_RETRY_MAX_MS: f64 = 300_000.0;
const SEAL_AND_SIGN_MS: f64 = 20.0;
const REBASE_MS: f64 = 2.0;
const HASH_US: f64 = 1.0;
const SERVER_WRITE_MS: f64 = 10.0;
const SERVER_STALE_MS: f64 = 1.0;
const EDIT_PER_MILLE: u64 = 500;
const JITTER_CAP_MS: f64 = 5_000.0;
const GIVE_UP_MS: f64 = 6.0 * 3_600_000.0;
const MOBILE_RTT_MS: f64 = 120.0;
const RTT_SIGMA: f64 = 0.6;
const PROJECT: Uuid = Uuid::from_u128(0x0141);
const EPOCH_KEY: [u8; 32] = [8; 32];

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn unit(&mut self) -> f64 {
        ((self.next() >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    }

    fn chance(&mut self, per_mille: u64) -> bool {
        self.next() % 1000 < per_mille
    }

    fn lognormal(&mut self, median: f64, sigma: f64) -> f64 {
        let z = (-2.0 * self.unit().ln()).sqrt() * (std::f64::consts::TAU * self.unit()).cos();
        median * (sigma * z).exp()
    }

    fn id(&mut self) -> Uuid {
        Uuid::from_u128(((self.next() as u128) << 64) | self.next() as u128 | 1)
    }
}

/// `Today`: `write_fresh`'s three attempts, then the entry waits and stops its project's entries
/// behind it until the replay is tried again (5 s, doubled up to 300 s). The others are mitigations.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Policy {
    Today,
    Unbounded,
    Jitter,
    DeltaIn409,
    Batch,
    UnboundedDeltaIn409,
    UnboundedBatch20,
}

/// `Cached`: the device keeps its tree's node hashes and rehashes only the ways it changes, at the
/// hashes per delta entry `super::Tree` takes (backlog 0.171).
/// `Reference`: what `apply_delta` and `root` do today, every leaf and node hashed again.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Tree {
    Cached,
    Reference,
}

#[derive(Clone, Copy)]
struct Config {
    devices: usize,
    writes: usize,
    rtt_ms: f64,
    spread_ms: f64,
    policy: Policy,
    tree: Tree,
}

/// Measured on this module's code for a project of `count` entries.
#[derive(Clone, Copy, Debug)]
struct Sizes {
    count: u64,
    entry_bytes: usize,
    manifest: usize,
    depth: f64,
    hashes_per_entry: f64,
    change_hashes: f64,
    path: usize,
    absent: usize,
    web_hashes: usize,
    root_ms: f64,
    delta_ms: f64,
}

fn fake_entry(rng: &mut Rng, slot: &str) -> Entry {
    let id = (slot != "project").then(|| rng.id().into());
    let rev = (slot != "history").then_some(1);
    let hash: [u8; 32] = Sha256::digest(rng.next().to_be_bytes()).into();
    Entry::new(&k_entry(&manifest_secret(&EPOCH_KEY)), slot, id, rev, &hash, 2).expect("a well-formed entry")
}

fn project_entries(rng: &mut Rng, count: u64) -> Vec<Entry> {
    let mut entries = vec![fake_entry(rng, "project")];
    for i in 1..count {
        let slot = match i % 40 {
            0 => "participant",
            1 => "rule",
            n if n % 2 == 0 => "expense",
            _ => "history",
        };
        entries.push(fake_entry(rng, slot));
    }
    entries.sort_by_cached_key(Entry::key);
    entries
}

fn nodes_and_empties(keys: &[[u8; 32]], depth: usize) -> u64 {
    match keys {
        [] | [_] => u64::from(keys.is_empty()),
        _ => {
            let split = keys.partition_point(|key| bit(key, depth) == 0);
            1 + nodes_and_empties(&keys[..split], depth + 1) + nodes_and_empties(&keys[split..], depth + 1)
        }
    }
}

fn siblings_of(way: &[u8]) -> usize {
    let z = u32::from_be_bytes(way[..4].try_into().expect("a length")) as usize;
    (way.len() - 8 - z) / 32
}

fn manifest_of(entries: &[Entry], mepoch: u64) -> Manifest {
    Manifest { project: PROJECT, epoch: 1, s: 1, mepoch, count: entries.len() as u64, root: root(entries).expect("ascending"), ext: vec![] }
}

fn sizes(count: u64) -> Sizes {
    let mut rng = Rng(SEED ^ count);
    let entries = project_entries(&mut rng, count);
    let keys: Vec<[u8; 32]> = entries.iter().map(Entry::key).collect();
    let hashes_per_entry = (2 * count + nodes_and_empties(&keys, 0)) as f64 / count as f64;
    let started = Instant::now();
    let kept = manifest_of(&entries, 7);
    let root_ms = started.elapsed().as_secs_f64() * 1e3;

    let expense = fake_entry(&mut rng, "expense");
    let history = fake_entry(&mut rng, "history");
    let entry_bytes = 8 + expense.bytes().len() + history.bytes().len();
    let manifest = kept.bytes().len() + 4 + 32;

    let probes = 16;
    let (mut path, mut absent, mut depth) = (0, 0, 0);
    for i in 0..probes {
        let held = &entries[(i * entries.len()) / probes];
        let way_to = way(&entries, &held.key()).expect("ascending");
        assert_eq!(check_path(&kept.root, &held.key(), &way_to).as_ref(), Ok(held));
        path += way_to.len();
        depth += siblings_of(&way_to);
        let new = fake_entry(&mut rng, "history").key();
        let none = way(&entries, &new).expect("ascending");
        assert_eq!(check_absent(&kept.root, &new, &none), Ok(()));
        absent += none.len();
        depth += siblings_of(&none);
    }
    let depth = depth as f64 / (2 * probes) as f64;
    let web_hashes = 2 * (depth.round() as usize + 3) + 2 * (depth.round() as usize + 1);

    let mut next = entries.clone();
    let mut delta: Vec<Entry> = (0..5).flat_map(|_| [fake_entry(&mut rng, "expense"), fake_entry(&mut rng, "history")]).collect();
    let edited = Entry { rev: Some(2), ..entries.iter().find(|e| e.slot == "expense").expect("an expense").clone() };
    delta.push(edited.clone());
    delta.sort_by_key(Entry::key);
    next.retain(|e| e.key() != edited.key());
    next.extend(delta.iter().cloned());
    next.sort_by_key(Entry::key);
    let served = manifest_of(&next, 8);
    let sent: Vec<Vec<u8>> = delta.iter().map(Entry::bytes).collect();
    let started = Instant::now();
    let applied = apply_delta(&entries, super::Answer::Delta(&sent), &served).expect("the delta holds");
    let delta_ms = started.elapsed().as_secs_f64() * 1e3;
    assert_eq!(applied, next);
    let mut cached = super::Tree::new(&entries).expect("ascending");
    let before = HASHES.with(|hashes| hashes.get());
    cached.apply_delta(super::Answer::Delta(&sent), &served).expect("the delta holds");
    let change_hashes = (HASHES.with(|hashes| hashes.get()) - before) as f64 / sent.len() as f64;
    assert_eq!(cached.entries(), next);

    Sizes { count, entry_bytes, manifest, depth, hashes_per_entry, change_hashes, path: path / probes, absent: absent / probes, web_hashes, root_ms, delta_ms }
}

#[derive(Clone, Copy)]
enum Request {
    Read,
    Write { expected: u64, writes: usize },
}

#[derive(Clone, Copy)]
enum Answer {
    Read(u64),
    Landed(u64),
    Stale(u64),
}

#[derive(Clone, Copy)]
enum Event {
    Arrive(usize, Request),
    Reply(usize, Answer),
    Wake(usize),
}

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Sync,
    Row,
    Delta,
    Write,
    Pace,
    Backoff,
}

struct Device {
    left: usize,
    basis: u64,
    expected: u64,
    batch: usize,
    attempts: usize,
    lost: u32,
    first_try: Option<f64>,
    round: i32,
    step: Step,
    rebase_hashes: f64,
    done: Option<f64>,
}

#[derive(Default, Clone)]
struct Stats {
    runs: u64,
    unfinished: u64,
    landed: u64,
    collided: u64,
    lost: u64,
    caps: u64,
    retries_max: u32,
    makespan_sum: f64,
    makespan_max: f64,
    wait_max: f64,
    missed_writes: u64,
    hashes: f64,
    bytes: u64,
}

struct Sim<'a> {
    cfg: Config,
    sizes: &'a Sizes,
    rng: Rng,
    now: f64,
    seq: u64,
    heap: BinaryHeap<Reverse<(u64, u64, usize)>>,
    events: Vec<Event>,
    devices: Vec<Device>,
    commits: Vec<(f64, u64)>,
    writes_at: Vec<usize>,
    tip: u64,
    free: f64,
    stats: Stats,
}

impl Sim<'_> {
    fn at(&mut self, when: f64, event: Event) {
        self.seq += 1;
        self.heap.push(Reverse(((when * 1e3) as u64, self.seq, self.events.len())));
        self.events.push(event);
    }

    fn one_way(&mut self) -> f64 {
        self.rng.lognormal(self.cfg.rtt_ms / 2.0, RTT_SIGMA)
    }

    fn send(&mut self, device: usize, after: f64, request: Request) {
        let arrive = self.now + after + self.one_way();
        self.at(arrive, Event::Arrive(device, request));
    }

    fn committed(&self, when: f64) -> u64 {
        let i = self.commits.partition_point(|(at, _)| *at <= when);
        if i == 0 {
            0
        } else {
            self.commits[i - 1].1
        }
    }

    fn entries_now(&self) -> f64 {
        self.sizes.count as f64 + 2.0 * self.writes_at.iter().sum::<usize>() as f64
    }

    fn change_hashes_now(&self) -> f64 {
        self.sizes.change_hashes + (self.entries_now() / self.sizes.count as f64).log2()
    }

    fn write_hashes(&self, batch: usize) -> f64 {
        match self.cfg.tree {
            Tree::Cached => 2.0 * batch as f64 * self.change_hashes_now(),
            Tree::Reference => self.sizes.hashes_per_entry * self.entries_now(),
        }
    }

    fn rebase_hashes(&self, missed: usize, batch: usize) -> f64 {
        match self.cfg.tree {
            Tree::Cached => 2.0 * (missed + batch) as f64 * self.change_hashes_now(),
            Tree::Reference => self.entries_now() + 2.0 * self.sizes.hashes_per_entry * self.entries_now(),
        }
    }

    fn start_session(&mut self, d: usize) {
        self.devices[d].step = Step::Sync;
        self.send(d, 0.0, Request::Read);
    }

    fn begin_entry(&mut self, d: usize) {
        let left = self.devices[d].left;
        let batch = match self.cfg.policy {
            Policy::Batch => left,
            Policy::UnboundedBatch20 => left.min(20),
            _ => 1,
        };
        self.devices[d].batch = batch;
        if (0..batch).any(|_| self.rng.chance(EDIT_PER_MILLE)) {
            self.devices[d].step = Step::Row;
            self.send(d, 0.0, Request::Read);
        } else {
            self.write(d, true);
        }
    }

    fn write(&mut self, d: usize, first: bool) {
        let batch = self.devices[d].batch;
        let compute = if first { SEAL_AND_SIGN_MS * batch as f64 + self.write_hashes(batch) * HASH_US / 1e3 } else { REBASE_MS + self.devices[d].rebase_hashes * HASH_US / 1e3 };
        let now = self.now;
        let device = &mut self.devices[d];
        device.expected = device.basis;
        device.first_try.get_or_insert(now);
        device.step = Step::Write;
        let expected = device.expected;
        self.send(d, compute, Request::Write { expected, writes: batch });
    }

    fn lost_race(&mut self, d: usize, stored: u64) {
        let (expected, batch) = (self.devices[d].expected, self.devices[d].batch);
        let missed: usize = self.writes_at[expected as usize + 1..=stored as usize].iter().sum();
        let rebase = self.rebase_hashes(missed, batch);
        let bytes = (missed + batch) * self.sizes.entry_bytes + 2 * self.sizes.manifest + 8;
        self.stats.lost += 1;
        self.stats.missed_writes += missed as u64;
        self.stats.hashes += rebase;
        self.stats.bytes += bytes as u64;
        let device = &mut self.devices[d];
        device.rebase_hashes = rebase;
        device.attempts += 1;
        device.lost += 1;
        let capped = matches!(self.cfg.policy, Policy::Today | Policy::Batch | Policy::DeltaIn409) && device.attempts >= ATTEMPTS;
        if capped {
            self.stats.caps += 1;
            device.attempts = 0;
            device.step = Step::Backoff;
            let wait = (REPLAY_RETRY_FIRST_MS * 2f64.powi(device.round)).min(REPLAY_RETRY_MAX_MS);
            device.round += 1;
            let when = self.now + wait;
            self.at(when, Event::Wake(d));
            return;
        }
        match self.cfg.policy {
            Policy::DeltaIn409 | Policy::UnboundedDeltaIn409 => {
                self.devices[d].basis = stored;
                self.write(d, false);
            }
            Policy::Jitter => {
                let lost = self.devices[d].lost.min(16) as i32;
                let wait = self.rng.unit() * (100.0 * 2f64.powi(lost)).min(JITTER_CAP_MS);
                self.devices[d].step = Step::Delta;
                let when = self.now + wait;
                self.at(when, Event::Wake(d));
            }
            _ => {
                self.devices[d].step = Step::Delta;
                self.send(d, 0.0, Request::Read);
            }
        }
    }

    fn landed(&mut self, d: usize, mepoch: u64) {
        let now = self.now;
        let device = &mut self.devices[d];
        self.stats.landed += device.batch as u64;
        self.stats.retries_max = self.stats.retries_max.max(device.lost);
        if device.lost > 0 {
            self.stats.collided += device.batch as u64;
        }
        let waited = now - device.first_try.take().unwrap_or(now);
        self.stats.wait_max = self.stats.wait_max.max(waited);
        device.basis = mepoch;
        device.left -= device.batch;
        device.attempts = 0;
        device.lost = 0;
        if device.left == 0 {
            device.done = Some(now);
        } else {
            device.step = Step::Pace;
            self.at(now + f64::from(REQUEST_PACE_MS), Event::Wake(d));
        }
    }

    fn handle(&mut self, event: Event) {
        match event {
            Event::Arrive(d, Request::Read) => {
                let stored = self.committed(self.now);
                let when = self.now + self.one_way();
                self.at(when, Event::Reply(d, Answer::Read(stored)));
            }
            Event::Arrive(d, Request::Write { expected, writes }) => {
                let start = self.now.max(self.free);
                if expected == self.tip {
                    self.tip += 1;
                    self.free = start + SERVER_WRITE_MS + writes as f64;
                    self.commits.push((self.free, self.tip));
                    self.writes_at.push(writes);
                    let when = self.free + self.one_way();
                    self.at(when, Event::Reply(d, Answer::Landed(self.tip)));
                } else {
                    self.free = start + SERVER_STALE_MS;
                    let when = self.free + self.one_way();
                    self.at(when, Event::Reply(d, Answer::Stale(self.tip)));
                }
            }
            Event::Reply(d, Answer::Read(stored)) => {
                self.devices[d].basis = stored;
                match self.devices[d].step {
                    Step::Sync => self.begin_entry(d),
                    Step::Row => self.write(d, true),
                    _ => self.write(d, false),
                }
            }
            Event::Reply(d, Answer::Landed(mepoch)) => self.landed(d, mepoch),
            Event::Reply(d, Answer::Stale(stored)) => self.lost_race(d, stored),
            Event::Wake(d) => match self.devices[d].step {
                Step::Pace => self.begin_entry(d),
                Step::Delta => self.send(d, 0.0, Request::Read),
                _ => self.start_session(d),
            },
        }
    }

    fn run(cfg: Config, sizes: &Sizes, seed: u64) -> Stats {
        let mut sim = Sim {
            cfg,
            sizes,
            rng: Rng(seed),
            now: 0.0,
            seq: 0,
            heap: BinaryHeap::new(),
            events: Vec::new(),
            devices: Vec::new(),
            commits: vec![(0.0, 1)],
            writes_at: vec![0, 0],
            tip: 1,
            free: 0.0,
            stats: Stats { runs: 1, ..Stats::default() },
        };
        for d in 0..cfg.devices {
            sim.devices.push(Device { left: cfg.writes, basis: 1, expected: 1, batch: 1, attempts: 0, lost: 0, first_try: None, round: 0, step: Step::Backoff, rebase_hashes: 0.0, done: None });
            let start = sim.rng.unit() * cfg.spread_ms;
            sim.at(start, Event::Wake(d));
        }
        while let Some(Reverse((when, _, index))) = sim.heap.pop() {
            sim.now = when as f64 / 1e3;
            if sim.now > GIVE_UP_MS {
                break;
            }
            sim.handle(sim.events[index]);
        }
        let done: Vec<Option<f64>> = sim.devices.iter().map(|d| d.done).collect();
        let mut stats = sim.stats;
        if done.iter().any(Option::is_none) {
            stats.unfinished = 1;
        }
        let makespan = done.iter().map(|d| d.unwrap_or(GIVE_UP_MS)).fold(0.0, f64::max) / 1e3;
        stats.makespan_sum = makespan;
        stats.makespan_max = makespan;
        stats
    }
}

fn runs(cfg: Config, sizes: &Sizes, runs: u64) -> Stats {
    let mut all = Stats::default();
    for n in 0..runs {
        let one = Sim::run(cfg, sizes, SEED + n);
        all.runs += 1;
        all.unfinished += one.unfinished;
        all.landed += one.landed;
        all.collided += one.collided;
        all.lost += one.lost;
        all.caps += one.caps;
        all.retries_max = all.retries_max.max(one.retries_max);
        all.makespan_sum += one.makespan_sum;
        all.makespan_max = all.makespan_max.max(one.makespan_max);
        all.wait_max = all.wait_max.max(one.wait_max);
        all.missed_writes += one.missed_writes;
        all.hashes += one.hashes;
        all.bytes += one.bytes;
    }
    all
}

fn per(numerator: f64, denominator: u64) -> f64 {
    if denominator == 0 {
        0.0
    } else {
        numerator / denominator as f64
    }
}

fn line(label: &str, cfg: Config, sizes: &Sizes) -> String {
    let solo = runs(Config { devices: 1, ..cfg }, sizes, RUNS);
    let s = runs(cfg, sizes, RUNS);
    format!(
        "| {label} | {:.2} | {:.0} % | {} | {:.2} | {:.1} / {:.1} | {:.1} | {:.1} | {:.1} | {:.0} | {:.0} | {} |",
        per(s.lost as f64, s.landed),
        per(100.0 * s.collided as f64, s.landed),
        s.retries_max,
        per(s.caps as f64, s.runs),
        per(s.makespan_sum, s.runs),
        s.makespan_max,
        per(solo.makespan_sum, solo.runs),
        s.wait_max / 1e3,
        per(s.missed_writes as f64, s.lost),
        per(s.bytes as f64, s.lost),
        per(s.hashes, s.lost),
        s.unfinished,
    )
}

const HEADER: &str = "| case | lost races / landed write | writes that lost once or more | max retries of one write | caps / run | drain s mean / max | solo s | longest write wait s | missed writes / lost | manifest B / lost | hashes / lost | unfinished |\n| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |";

fn base(devices: usize, writes: usize) -> Config {
    Config { devices, writes, rtt_ms: MOBILE_RTT_MS, spread_ms: 1_000.0, policy: Policy::Today, tree: Tree::Cached }
}

#[test]
#[ignore]
fn mepoch_cas_measure() {
    let counts = [100u64, 1_000, 10_000, 50_000];
    let all: Vec<Sizes> = counts.iter().map(|&n| sizes(n)).collect();
    println!("| n | entry bytes per write | manifest B | mean depth | hashes per entry (full root) | hashes per delta entry (kept tree) | path B | absent B | web hashes per lost race | root ms | apply_delta ms |\n| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |");
    for s in &all {
        println!("| {} | {} | {} | {:.1} | {:.2} | {:.1} | {} | {} | {} | {:.1} | {:.1} |", s.count, s.entry_bytes, s.manifest, s.depth, s.hashes_per_entry, s.change_hashes, s.path, s.absent, s.web_hashes, s.root_ms, s.delta_ms);
    }
    for tree in [Tree::Cached, Tree::Reference] {
        println!("\n{tree:?} tree, policy Today, RTT median {MOBILE_RTT_MS} ms, starts within 1 s, {RUNS} seeds per row\n{HEADER}");
        for devices in [2, 3, 5, 10] {
            for writes in [1, 10, 100] {
                for s in &all {
                    let cfg = Config { tree, ..base(devices, writes) };
                    println!("{}", line(&format!("N {devices}, k {writes}, n {}", s.count), cfg, s));
                }
            }
        }
    }
    for policy in [Policy::Unbounded, Policy::UnboundedBatch20] {
        println!("\nCached tree, policy {policy:?}, n 10000\n{HEADER}");
        for devices in [2, 3, 5, 10] {
            for writes in [1, 10, 100] {
                let cfg = Config { policy, ..base(devices, writes) };
                println!("{}", line(&format!("N {devices}, k {writes}"), cfg, &all[2]));
            }
        }
    }
    println!("\nSensitivity and mitigations, cached tree unless named\n{HEADER}");
    for (devices, writes, at) in [(5, 10, 1), (10, 100, 2)] {
        let s = &all[at];
        let cfg = base(devices, writes);
        let cases = [
            ("Today", cfg),
            ("Today, RTT 40 ms", Config { rtt_ms: 40.0, ..cfg }),
            ("Today, RTT 400 ms", Config { rtt_ms: 400.0, ..cfg }),
            ("Today, starts over 60 s", Config { spread_ms: 60_000.0, ..cfg }),
            ("Today, reference tree", Config { tree: Tree::Reference, ..cfg }),
            ("Unbounded", Config { policy: Policy::Unbounded, ..cfg }),
            ("Jitter", Config { policy: Policy::Jitter, ..cfg }),
            ("DeltaIn409", Config { policy: Policy::DeltaIn409, ..cfg }),
            ("Batch", Config { policy: Policy::Batch, ..cfg }),
            ("Batch, reference tree", Config { policy: Policy::Batch, tree: Tree::Reference, ..cfg }),
            ("UnboundedDeltaIn409", Config { policy: Policy::UnboundedDeltaIn409, ..cfg }),
            ("UnboundedBatch20", Config { policy: Policy::UnboundedBatch20, ..cfg }),
            ("Unbounded, reference tree", Config { policy: Policy::Unbounded, tree: Tree::Reference, ..cfg }),
        ];
        for (name, cfg) in cases {
            println!("{}", line(&format!("N {devices}, k {writes}, n {}: {name}", s.count), cfg, s));
        }
    }
}

#[test]
fn every_write_lands_once_and_a_seed_repeats() {
    let sizes = Sizes { count: 100, entry_bytes: 166, manifest: 151, depth: 8.0, hashes_per_entry: 3.4, change_hashes: 10.0, path: 400, absent: 380, web_hashes: 40, root_ms: 0.0, delta_ms: 0.0 };
    for policy in [Policy::Today, Policy::Unbounded, Policy::Jitter, Policy::DeltaIn409, Policy::Batch, Policy::UnboundedDeltaIn409, Policy::UnboundedBatch20] {
        let cfg = Config { policy, ..base(3, 10) };
        let one = Sim::run(cfg, &sizes, SEED);
        let again = Sim::run(cfg, &sizes, SEED);
        assert_eq!((one.landed, one.lost, one.unfinished), (30, again.lost, 0), "{policy:?}");
        assert_eq!(one.makespan_sum, again.makespan_sum, "{policy:?}");
    }
    let alone = Sim::run(Config { devices: 1, ..base(1, 10) }, &sizes, SEED);
    assert_eq!((alone.landed, alone.lost), (10, 0));
}
