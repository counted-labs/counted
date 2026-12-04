//! The write queue as storage keys (SPEC §15.9.5): one key per entry, written once and never
//! rewritten, markers for what landed or left, read whole and resolved in memory. Nothing here reads
//! a key and writes it back, so a stale read in one tab can delay or repeat a send, never lose one.

use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use uuid::Uuid;

use super::offline_queue::{end_name, Build, Entry, Gone, MoveOf, Moving, OpKind, Slot, Status, Under, BUILD, NEEDS_CHOICE};

pub const PREFIX: &str = "counted_q.";
/// Where builds before 3.4.0 keep theirs, one array written back whole (Q0).
pub const OLD_KEY: &str = "counted_offline_queue";
/// The empty array 3.4.0 empties the old key with, one space inside, which no older build writes (Q0).
pub const EMPTIED: &str = "[ ]";
const MARKERS_KEPT_MS: i64 = 30 * 24 * 3600 * 1000;

/// The one seam between the queue and where it is stored, so that the tests can stand in for it.
pub trait Store {
    fn get(&self, key: &str) -> Option<String>;
    fn set(&mut self, key: &str, value: &str) -> bool;
    fn remove(&mut self, key: &str);
    /// Every key under the prefix, with its value.
    fn all(&self) -> Vec<(String, String)>;
    fn now_ms(&self) -> i64;
    fn seen_seq(&self) -> i64;
    fn saw_seq(&mut self, seq: i64);
    /// The entries of the old key this tab received or read that have no `o` key yet, as one array,
    /// in this tab's memory (Q0).
    fn kept(&self) -> Option<String>;
    fn set_kept(&mut self, text: Option<String>);
}

#[derive(Debug, Clone, PartialEq)]
enum Key {
    Entry(Uuid),
    Version(Uuid),
    Landed(Uuid, i64),
    Left(Uuid, i64),
    Replaced(Uuid, i64),
    LandedBefore(Uuid),
    Moved(Uuid),
    Stamp(Uuid, i64),
    Forgotten(Uuid, i64),
    Erased(i64),
    /// F2, from 3.5.0: the creation of an `arrive` may have been sent.
    Arrived(Uuid),
}

fn uuid_part(s: &str) -> Option<Uuid> {
    Uuid::parse_str(s).ok().filter(|id| id.to_string() == s)
}

fn int_part(s: &str) -> Option<i64> {
    s.parse::<i64>().ok().filter(|n| n.to_string() == s)
}

fn generation(s: &str) -> Option<i64> {
    int_part(s).filter(|g| *g >= 0)
}

fn parse_key(key: &str) -> Option<Key> {
    let parts: Vec<&str> = key.strip_prefix(PREFIX)?.split('.').collect();
    Some(match parts[..] {
        ["e", id] => Key::Entry(uuid_part(id)?),
        ["v", id, rid] => {
            uuid_part(rid)?;
            Key::Version(uuid_part(id)?)
        }
        ["l", id, g] => Key::Landed(uuid_part(id)?, generation(g)?),
        ["x", id, g] => Key::Left(uuid_part(id)?, generation(g)?),
        ["s", id, g] => Key::Replaced(uuid_part(id)?, generation(g)?),
        ["i", id] => Key::LandedBefore(uuid_part(id)?),
        ["o", id] => Key::Moved(uuid_part(id)?),
        ["t", id, seq] => Key::Stamp(uuid_part(id)?, int_part(seq)?),
        ["p", project, seq] => Key::Forgotten(uuid_part(project)?, int_part(seq)?),
        ["z", seq] => Key::Erased(int_part(seq)?),
        ["a", id] => Key::Arrived(uuid_part(id)?),
        _ => return None,
    })
}

pub fn arrived_key(id: Uuid) -> String {
    marker_key("a", id, None)
}

pub fn entry_key(id: Uuid) -> String {
    format!("{PREFIX}e.{id}")
}

pub fn version_key(id: Uuid, rid: Uuid) -> String {
    format!("{PREFIX}v.{id}.{rid}")
}

fn marker_key(kind: &str, id: Uuid, gen: Option<i64>) -> String {
    match gen {
        Some(g) => format!("{PREFIX}{kind}.{id}.{g}"),
        None => format!("{PREFIX}{kind}.{id}"),
    }
}

fn uuid_in(value: Option<&Value>) -> Option<Uuid> {
    value.and_then(Value::as_str).and_then(|s| Uuid::parse_str(s).ok())
}

/// The `seq` of what this build writes next (Q2): the milliseconds since the epoch, or one more
/// than the greatest `seq` it has read or written.
fn next_seq(store: &mut dyn Store) -> i64 {
    let seq = store.now_ms().max(store.seen_seq().saturating_add(1));
    store.saw_seq(seq);
    seq
}

fn seq_value(store: &mut dyn Store) -> String {
    json!({ "seq": next_seq(store) }).to_string()
}

#[derive(Debug, Clone)]
struct Marker {
    key: String,
    id: Uuid,
    seq: Option<i64>,
}

/// How an id named in `after` left the queue, by its markers of the greatest generation (Q3 step 2).
enum End {
    Replaced(Option<Uuid>),
    Landed(Option<i64>),
    Left,
}

/// Every key under the prefix as one read saw them, read as `build` reads them.
#[derive(Debug, Clone)]
pub struct Snapshot {
    build: Build,
    versions: BTreeMap<Uuid, Vec<Entry>>,
    landed: HashMap<Uuid, BTreeMap<i64, Option<i64>>>,
    left: HashMap<Uuid, BTreeSet<i64>>,
    replaced: HashMap<Uuid, BTreeMap<i64, Option<Uuid>>>,
    landed_before: HashSet<Uuid>,
    moved: HashSet<Uuid>,
    stamps: HashMap<Uuid, i64>,
    stamp_keys: Vec<(Uuid, String)>,
    forgotten: HashMap<Uuid, i64>,
    erased: Option<i64>,
    markers: Vec<Marker>,
    /// From 3.5.0, the `a` keys (F2): each `arrive` committed, with what its value names (U1).
    arrived: HashMap<Uuid, Arrived>,
    arrived_markers: Vec<Marker>,
}

impl Snapshot {
    fn empty(build: Build) -> Snapshot {
        Snapshot {
            build,
            versions: BTreeMap::new(),
            landed: HashMap::new(),
            left: HashMap::new(),
            replaced: HashMap::new(),
            landed_before: HashSet::new(),
            moved: HashSet::new(),
            stamps: HashMap::new(),
            stamp_keys: Vec::new(),
            forgotten: HashMap::new(),
            erased: None,
            markers: Vec::new(),
            arrived: HashMap::new(),
            arrived_markers: Vec::new(),
        }
    }

    /// As the build production runs reads it, 3.5.0.
    pub fn read(store: &mut dyn Store) -> Snapshot {
        Snapshot::read_as(BUILD, store)
    }

    pub fn read_as(build: Build, store: &mut dyn Store) -> Snapshot {
        let mut snap = Snapshot::empty(build);
        let mut max_seq = i64::MIN;
        for (key, value) in store.all() {
            let parsed: Option<Value> = serde_json::from_str(&value).ok();
            let marker_seq = parsed.as_ref().and_then(|v| v.get("seq")).and_then(Value::as_i64);
            let marker = |snap: &mut Snapshot, id: Uuid| snap.markers.push(Marker { key: key.clone(), id, seq: marker_seq });
            match parse_key(&key) {
                Some(Key::Entry(id)) => snap.add_version(id, &key, parsed.unwrap_or(Value::String(value)), false),
                Some(Key::Version(id)) => snap.add_version(id, &key, parsed.unwrap_or(Value::String(value)), true),
                Some(Key::Landed(id, g)) => {
                    let row = parsed.as_ref().and_then(|v| v.get("row")).and_then(Value::as_i64);
                    snap.landed.entry(id).or_default().insert(g, row);
                    marker(&mut snap, id);
                }
                Some(Key::Left(id, g)) => {
                    snap.left.entry(id).or_default().insert(g);
                    marker(&mut snap, id);
                }
                Some(Key::Replaced(id, g)) => {
                    let by = uuid_in(parsed.as_ref().and_then(|v| v.get("by")));
                    snap.replaced.entry(id).or_default().insert(g, by);
                    marker(&mut snap, id);
                }
                Some(Key::LandedBefore(id)) => {
                    snap.landed_before.insert(id);
                    marker(&mut snap, id);
                }
                Some(Key::Moved(id)) => {
                    snap.moved.insert(id);
                }
                Some(Key::Stamp(id, seq)) => {
                    let at = snap.stamps.entry(id).or_insert(seq);
                    *at = (*at).min(seq);
                    snap.stamp_keys.push((id, key.clone()));
                    max_seq = max_seq.max(seq);
                }
                Some(Key::Forgotten(project, seq)) => {
                    let at = snap.forgotten.entry(project).or_insert(seq);
                    *at = (*at).max(seq);
                    max_seq = max_seq.max(seq);
                }
                Some(Key::Erased(seq)) => {
                    snap.erased = Some(snap.erased.map_or(seq, |z| z.max(seq)));
                    max_seq = max_seq.max(seq);
                }
                Some(Key::Arrived(id)) if build >= Build::V350 => {
                    let field = |name: &str| parsed.as_ref().and_then(|v| v.get(name));
                    let arrived = Arrived { seq: marker_seq, project: uuid_in(field("project")), of: uuid_in(field("of")), from: uuid_in(field("from")), row: field("row").and_then(Value::as_i64) };
                    snap.arrived.insert(id, arrived);
                    snap.arrived_markers.push(Marker { key: key.clone(), id, seq: marker_seq });
                }
                Some(Key::Arrived(_)) | None => {}
            }
            max_seq = max_seq.max(marker_seq.unwrap_or(i64::MIN));
        }
        if max_seq > i64::MIN {
            store.saw_seq(max_seq.max(store.seen_seq()));
        }
        for (id, seq) in &snap.stamps {
            snap.versions.get_mut(id).into_iter().flatten().for_each(|v| v.seq = *seq);
        }
        snap
    }

    /// A version 3.4.0 holds (a `v` key is written from 3.4.1, which it replays none of), or an `e`
    /// key whose value names another id or a generation: held, kept, listed. From 3.4.1 a `v` key
    /// whose value names its id is the entry at its `gen` (Q1).
    fn add_version(&mut self, id: Uuid, key: &str, raw: Value, later: bool) {
        let mut entry = Entry::read_as(self.build, raw, if later { Under::VersionKey } else { Under::EntryKey });
        let gen = match later {
            true => entry.raw().get("gen").and_then(Value::as_i64).filter(|g| *g >= 1).unwrap_or(0),
            false => 0,
        };
        if (later && self.build < Build::V341) || entry.id != Some(id) {
            entry.op = None;
        }
        entry.id = Some(id);
        entry.key = key.to_string();
        entry.gen = gen;
        self.versions.entry(id).or_default().push(entry);
    }

    fn covered(&self, id: Uuid, gen: i64) -> bool {
        self.landed.get(&id).is_some_and(|m| m.range(gen..).next().is_some())
            || self.left.get(&id).is_some_and(|m| m.range(gen..).next().is_some())
            || self.replaced.get(&id).is_some_and(|m| m.range(gen..).next().is_some())
    }

    fn dropped(&self, version: &Entry) -> bool {
        self.erased.is_some_and(|z| version.seq <= z)
            || version.project.and_then(|p| self.forgotten.get(&p)).is_some_and(|p| version.seq <= *p)
    }

    /// Q2a: no `l`, `x` or `s` key of its id at its generation or above, and no `p` or `z` key
    /// that ended it.
    pub fn is_live(&self, version: &Entry) -> bool {
        version.id.is_some_and(|id| !self.covered(id, version.gen)) && !self.dropped(version)
    }

    /// Q2a: the live version of greatest `gen`, then `seq`, then key.
    fn live(&self, id: Uuid) -> Option<&Entry> {
        self.versions
            .get(&id)?
            .iter()
            .filter(|v| self.is_live(v))
            .max_by(|a, b| (a.gen, a.seq, &a.key).cmp(&(b.gen, b.seq, &b.key)))
    }

    fn knows(&self, id: Uuid) -> bool {
        self.versions.contains_key(&id)
            || self.landed.contains_key(&id)
            || self.left.contains_key(&id)
            || self.replaced.contains_key(&id)
            || self.landed_before.contains(&id)
            || self.moved.contains(&id)
    }

    /// Q3, its four steps, for an entry that names `target` in `after`. A cycle, or a target with no
    /// `e`, `v`, `l`, `x`, `s` or `i` key, waits and is listed (Q9).
    fn after(&self, target: Uuid, visiting: &mut Vec<Uuid>) -> Status {
        if visiting.contains(&target) {
            return Status::Stuck;
        }
        if let Some(live) = self.live(target) {
            return match self.status(live, visiting) {
                Status::Leaves => Status::Leaves,
                _ => Status::Waits,
            };
        }
        match self.end_of(target) {
            Some(End::Replaced(None)) => Status::Stuck,
            Some(End::Replaced(Some(by))) => {
                visiting.push(target);
                let status = self.after(by, visiting);
                visiting.pop();
                status
            }
            Some(End::Landed(_)) => Status::Ready,
            Some(End::Left) => Status::Leaves,
            None if self.landed_before.contains(&target) => Status::Ready,
            None => Status::Stuck,
        }
    }

    /// Q3 step 2: the greatest generation among the `l`, `x` and `s` keys of `target` and its keys a
    /// `p` or `z` key ended, each of those counting as an `x`; at one generation `s`, then `l`.
    fn end_of(&self, target: Uuid) -> Option<End> {
        let ended = self.versions.get(&target).into_iter().flatten().filter(|v| self.dropped(v)).map(|v| v.gen).max();
        let g = [
            self.landed.get(&target).and_then(|m| m.keys().next_back()).copied(),
            self.left.get(&target).and_then(|m| m.iter().next_back()).copied(),
            self.replaced.get(&target).and_then(|m| m.keys().next_back()).copied(),
            ended,
        ]
        .into_iter()
        .flatten()
        .max()?;
        if let Some(by) = self.replaced.get(&target).and_then(|m| m.get(&g)) {
            return Some(End::Replaced(*by));
        }
        if let Some(row) = self.landed.get(&target).and_then(|m| m.get(&g)) {
            return Some(End::Landed(*row));
        }
        Some(End::Left)
    }

    /// The row and the clear id an entry that names a creation in `after` is addressed by (SPEC
    /// §15.9.5): the `s` keys followed through their `by`, then the row the `l` key of the landing
    /// holds, and the id of the creation that landed. `None` while the named entry is live, when it
    /// left without landing, landed with no row known, or the `s` keys form a cycle.
    pub fn addressed(&self, entry: &Entry) -> Option<(i64, Uuid)> {
        let mut at = entry.after?;
        let mut seen = Vec::new();
        loop {
            if seen.contains(&at) || self.live(at).is_some() {
                return None;
            }
            seen.push(at);
            match self.end_of(at)? {
                End::Replaced(by) => at = by?,
                End::Landed(row) => return Some((row?, at)),
                End::Left => return None,
            }
        }
    }

    /// M1, from 3.5.0: what an `arrive` knows of the `remove` it names in `of`, and whether its `a`
    /// key is stored.
    fn moving(&self, entry: &Entry) -> Option<Moving> {
        let (true, Some(of), Some(id)) = (self.build >= Build::V350, entry.of(), entry.id) else { return None };
        let remove = match self.live(of) {
            Some(_) => MoveOf::Live,
            None => match self.end_of(of) {
                Some(End::Left) => MoveOf::Ended,
                Some(_) => MoveOf::Other,
                None if self.landed_before.contains(&of) => MoveOf::Other,
                None => MoveOf::Unknown,
            },
        };
        Some(Moving { of, remove, committed: self.arrived.contains_key(&id) })
    }

    /// The project an `arrive`'s `a` key names (F2): where its copy went, once it has landed.
    pub fn arrived_in(&self, id: Uuid) -> Option<Uuid> {
        self.arrived.get(&id).and_then(|a| a.project)
    }

    /// U2, from 3.5.0: each copy left behind, whose `a` key names its move whole (U1): the move's
    /// `remove` ended by an `x` key with no `l` key and no live key; no `p` key of either project
    /// at or after the commit; the copy no longer live, landed or ended; no live entry on the
    /// original's row; no live entry on the copy in the target project, naming its id or its row
    /// once landed: the user's own change of the copy goes first.
    pub fn left_behind(&self) -> Vec<LeftBehind> {
        let entries = self.entries();
        self.arrived
            .iter()
            .filter_map(|(copy, a)| {
                let (Some(seq), Some(into), Some(remove), Some(from), Some(row)) = (a.seq, a.project, a.of, a.from, a.row) else { return None };
                let remove_ended = self.live(remove).is_none() && self.left.contains_key(&remove) && !self.landed.contains_key(&remove) && !self.replaced.contains_key(&remove);
                let forgotten = [from, into].iter().any(|p| self.forgotten.get(p).is_some_and(|at| *at >= seq));
                let copy_end = match (self.live(*copy), self.landed.contains_key(copy), self.left.contains_key(copy)) {
                    (Some(_), _, _) => return None,
                    (None, true, _) => CopyEnd::Landed,
                    (None, false, true) => CopyEnd::Left { at: self.left_seq(*copy) },
                    (None, false, false) => return None,
                };
                let on_original = entries.iter().any(|e| e.project == Some(from) && e.row() == Some(row));
                let copy_row = self.landing(*copy).flatten();
                let on_copy = entries.iter().any(|e| e.project == Some(into) && (names_eid(e, *copy) || (copy_row.is_some() && e.row() == copy_row)));
                (remove_ended && !forgotten && !on_original && !on_copy).then_some(LeftBehind { copy: *copy, remove, from, row, into, copy_end })
            })
            .collect()
    }

    /// U2 once `tidy` has run on this read: storage read again when it ended an entry by rule, which
    /// may be the move's `remove`.
    pub fn left_behind_after_tidy(&self, store: &mut dyn Store) -> Vec<LeftBehind> {
        if self.build < Build::V350 {
            return Vec::new();
        }
        match self.entries().iter().any(|e| e.status == Status::Leaves) {
            true => Snapshot::read_as(self.build, store).left_behind(),
            false => self.left_behind(),
        }
    }

    fn left_seq(&self, id: Uuid) -> Option<i64> {
        let prefix = format!("{PREFIX}x.{id}.");
        self.markers.iter().filter(|m| m.id == id && m.key.starts_with(&prefix)).filter_map(|m| m.seq).max()
    }

    pub fn committed(&self, id: Uuid) -> bool {
        self.arrived.contains_key(&id)
    }

    fn status(&self, entry: &Entry, visiting: &mut Vec<Uuid>) -> Status {
        let Some(id) = entry.id else { return Status::Held };
        visiting.push(id);
        let after = entry.after.map_or(Status::Ready, |a| self.after(a, visiting));
        visiting.pop();
        let after = match (after, self.moving(entry)) {
            (Status::Leaves, _) => Status::Leaves,
            (_, Some(Moving { remove: MoveOf::Ended, committed: false, .. })) => Status::Leaves,
            (_, Some(Moving { remove: MoveOf::Unknown | MoveOf::Other, .. })) => Status::Stuck,
            (after, _) => after,
        };
        match after {
            Status::Leaves => Status::Leaves,
            _ if entry.op.is_none() => Status::Held,
            _ if self.in_cycle(id) => Status::Stuck,
            Status::Ready | Status::Waits if entry.parked() => Status::Parked,
            other => other,
        }
    }

    fn in_cycle(&self, id: Uuid) -> bool {
        let mut seen = vec![id];
        let mut at = id;
        while let Some(next) = self.live(at).and_then(|e| e.after) {
            if next == id {
                return true;
            }
            if seen.contains(&next) {
                return false;
            }
            seen.push(next);
            at = next;
        }
        false
    }

    /// Every live entry with its status, in the order of `seq`, then `id`; those that leave by rule
    /// (Q3) included.
    pub fn entries(&self) -> Vec<Entry> {
        let mut out: Vec<Entry> = self
            .versions
            .keys()
            .filter_map(|id| self.live(*id))
            .map(|live| {
                let mut entry = live.clone();
                entry.status = self.status(live, &mut Vec::new());
                if self.build >= Build::V350 {
                    entry.moving = self.moving(live);
                    entry.overtaken = self.overtaken(live);
                }
                entry
            })
            .collect();
        out.sort_by_key(|e| (e.seq, e.id));
        out
    }

    /// The queue (Q2): the live entries that do not leave by rule.
    pub fn queue(&self) -> Vec<Entry> {
        self.entries().into_iter().filter(|e| e.status != Status::Leaves).collect()
    }

    /// The old key's entries not moved yet (Q0), last and in their order, each stamped `now_ms` plus
    /// its place, as the screen shows them until the replay moves them: never sent from here, and a
    /// discard of one writes its `x` key, after which the move skips it.
    pub fn not_moved(&self, old: Option<String>, now_ms: i64) -> Vec<Entry> {
        let Some(Value::Array(old)) = old.and_then(|text| serde_json::from_str(&text).ok()) else { return Vec::new() };
        let mut seen: HashSet<Uuid> = HashSet::new();
        old.into_iter()
            .enumerate()
            .filter_map(|(place, raw)| {
                let id = uuid_in(raw.get("id"))?;
                if self.knows(id) || !seen.insert(id) {
                    return None;
                }
                let mut entry = Entry::read(raw);
                entry.key = OLD_KEY.to_string();
                entry.seq = now_ms.saturating_add(place as i64);
                if entry.op.is_some() && entry.after.is_some_and(|a| self.live(a).is_some() || seen.contains(&a)) {
                    entry.status = Status::Waits;
                }
                Some(entry)
            })
            .collect()
    }

    /// How `id` landed, once nothing of it is live: `Some(row)`, the row its `l` key names, `None`
    /// inside when it names none (stored once, deleted since).
    pub fn landing(&self, id: Uuid) -> Option<Option<i64>> {
        if self.live(id).is_some() {
            return None;
        }
        match self.end_of(id)? {
            End::Landed(row) => Some(row),
            _ => None,
        }
    }

    /// The row a creation landed as, written in its `l` key.
    pub fn landed_row(&self, id: Uuid) -> Option<i64> {
        self.landed.get(&id)?.values().flatten().next_back().copied()
    }

    /// What would leave with `project` (Q3), dependents in other projects included.
    pub fn dropped_with(&self, project: Uuid) -> usize {
        let mut without = self.clone();
        without.forgotten.insert(project, i64::MAX);
        self.queue().len() - without.queue().len()
    }

    /// The `l`, `x` and `s` keys of `id` read here, as `ends` names them.
    pub fn ends_of(&self, id: Uuid) -> BTreeSet<String> {
        let names = |kind: &'static str, gens: Vec<i64>| gens.into_iter().map(move |g| end_name(kind, id, g));
        let landed = self.landed.get(&id).map(|m| m.keys().copied().collect()).unwrap_or_default();
        let left = self.left.get(&id).map(|m| m.iter().copied().collect()).unwrap_or_default();
        let replaced = self.replaced.get(&id).map(|m| m.keys().copied().collect()).unwrap_or_default();
        names("l", landed).chain(names("x", left)).chain(names("s", replaced)).collect()
    }

    /// SPEC §15.9.5: an entry with `ends` is sent only while every `l`, `x` or `s` key of its id
    /// read here is in `ends`; otherwise it is parked again.
    pub fn overtaken(&self, entry: &Entry) -> bool {
        let (Some(ends), Some(id)) = (entry.ends(), entry.id) else { return false };
        !self.ends_of(id).is_subset(ends)
    }

    fn version_keys_up_to(&self, id: Uuid, gen: i64) -> Vec<String> {
        self.versions.get(&id).into_iter().flatten().filter(|v| v.gen <= gen).map(|v| v.key.clone()).collect()
    }
}

/// Q2: every `p` and `z` key stored counts as read before a `seq` is drawn.
fn see_ends(store: &mut dyn Store) {
    let ends = store.all().into_iter().filter_map(|(key, _)| match parse_key(&key) {
        Some(Key::Erased(seq) | Key::Forgotten(_, seq)) => Some(seq),
        _ => None,
    });
    if let Some(seq) = ends.max() {
        store.saw_seq(seq);
    }
}

/// Q2d: written in the order given, those that name others in `after` first; on a throw, what was
/// written is removed again and nothing is made. Every `p` and `z` key stored is read first (Q2), so
/// that no entry is stamped at or below a forget or an erase this tab can see.
pub fn write_entries(store: &mut dyn Store, entries: &[Value]) -> bool {
    see_ends(store);
    let mut written: Vec<String> = Vec::new();
    for raw in entries {
        let (Some(id), Value::Object(fields)) = (uuid_in(raw.get("id")), raw) else {
            written.iter().for_each(|key| store.remove(key));
            return false;
        };
        let mut fields = fields.clone();
        fields.insert("seq".into(), json!(next_seq(store)));
        let key = entry_key(id);
        if !store.set(&key, &Value::Object(fields).to_string()) {
            written.iter().for_each(|key| store.remove(key));
            return false;
        }
        written.push(key);
    }
    true
}

fn mark_then_remove(store: &mut dyn Store, snap: &Snapshot, marker: String, value: String, id: Uuid, gen: i64) -> bool {
    if !store.set(&marker, &value) {
        return false;
    }
    snap.version_keys_up_to(id, gen).iter().for_each(|key| store.remove(key));
    true
}

/// Q2b: `l` for the generation sent, as `row` for a creation, then the keys up to it. An `l` key
/// storage already holds for that generation with the same `row`, written by a tab whose send
/// crossed this one, is not written again (I2); the keys up to it are still removed.
pub fn land(store: &mut dyn Store, snap: &Snapshot, entry: &Entry, row: Option<i64>) -> bool {
    let Some(id) = entry.id else { return false };
    let marker = marker_key("l", id, Some(entry.gen));
    let stored_row = store.get(&marker).and_then(|v| serde_json::from_str::<Value>(&v).ok()).map(|v| v.get("row").and_then(Value::as_i64));
    if stored_row == Some(row) {
        snap.version_keys_up_to(id, entry.gen).iter().for_each(|key| store.remove(key));
        return true;
    }
    let mut value = json!({ "seq": next_seq(store) });
    if let Some(row) = row {
        value["row"] = json!(row);
    }
    mark_then_remove(store, snap, marker, value.to_string(), id, entry.gen)
}

/// Q3: an entry that leaves for any reason but its landing gets its `x` key; what names it in
/// `after` leaves by rule.
pub fn leave(store: &mut dyn Store, snap: &Snapshot, entry: &Entry) -> bool {
    let Some(id) = entry.id else { return false };
    let value = seq_value(store);
    mark_then_remove(store, snap, marker_key("x", id, Some(entry.gen)), value, id, entry.gen)
}

/// Q2b, Q7: the next version of `entry`, holding `op` and `state`: stored under a new `v` key named
/// by `rid`, with the entry's id, one generation more and the entry's `seq`, before the keys it
/// supersedes are removed. A version that cannot be written leaves the keys as they are (Q2c). Only
/// a snapshot read as 3.4.1 writes one, of an entry it can read that storage still holds live at
/// that generation, and a version holds a `write` or a `remove`. A version without `state` is its
/// user's choice: it carries `ends`, the `l`, `x` and `s` keys of the entry in `snap`, the read
/// the user decided on, so that a key that reached storage since parks it again. A version parked
/// again for such a key carries those `snap` holds too, which tells its user it may be sent again.
/// Deleted wins: a version keeps its entry's project, slot, `eid`, `row` and type, so none turns an
/// entry that names a row into a creation or a creation into anything else; only a park turns a
/// type up to 3.4.0 into the `write` or `remove` SPEC 15.9.5 names for it, and a park of a `write`
/// or a `remove` keeps its `op`. A choice is written only on a parked entry, and none on a creation,
/// whose one choice, parked for a 404, is its discard. A version whose `op` this build cannot read is never written.
pub fn write_version(store: &mut dyn Store, snap: &Snapshot, entry: &Entry, op: &OpKind, state: Option<&str>, rid: Uuid) -> bool {
    let Some((id, fields)) = version_of(snap, entry, op, state, None) else { return false };
    write_fields(store, snap.build, id, entry.gen, fields, rid)
}

/// A user's choice `op` as [`write_version`] writes it, its `ends` the names `read` holds: the
/// `l`, `x` and `s` keys of the entry in the read the user decided on, which a sheet makes when
/// it opens, so that a key that reached storage while the sheet was open parks the version again.
pub fn write_chosen(store: &mut dyn Store, snap: &Snapshot, entry: &Entry, op: &OpKind, read: &BTreeSet<String>, rid: Uuid) -> bool {
    let Some((id, fields)) = version_of(snap, entry, op, None, Some(read)) else { return false };
    write_fields(store, snap.build, id, entry.gen, fields, rid)
}

fn write_fields(store: &mut dyn Store, build: Build, id: Uuid, gen: i64, fields: serde_json::Map<String, Value>, rid: Uuid) -> bool {
    let Some(now) = live_at(store, build, id, gen) else { return false };
    if !store.set(&version_key(id, rid), &Value::Object(fields).to_string()) {
        return false;
    }
    now.version_keys_up_to(id, gen).iter().for_each(|key| store.remove(key));
    true
}

/// F1, from 3.5.0: an `arrive` parked for its user, its `op` kept and the reason at its top level
/// as `gone`, read back as that reason before it is written. Only discarded after (M8).
pub fn park_arrive(store: &mut dyn Store, snap: &Snapshot, entry: &Entry, gone: Gone, rid: Uuid) -> bool {
    let Some(op) = entry.op.as_ref().map(|queued| queued.op.clone()).filter(|op| matches!(op, OpKind::Arrive(_))) else { return false };
    let Some((id, mut fields)) = version_of(snap, entry, &op, Some(NEEDS_CHOICE), None) else { return false };
    fields.insert("gone".into(), json!(gone.name()));
    if Entry::read_as(snap.build, Value::Object(fields.clone()), Under::VersionKey).gone() != Some(gone) {
        return false;
    }
    write_fields(store, snap.build, id, entry.gen, fields, rid)
}

/// Whether [`write_version`] takes this version of `entry`, storage aside: false for one it never
/// writes, whatever storage holds.
pub fn takes_version(snap: &Snapshot, entry: &Entry, op: &OpKind, state: Option<&str>) -> bool {
    version_of(snap, entry, op, state, None).is_some()
}

fn version_of(snap: &Snapshot, entry: &Entry, op: &OpKind, state: Option<&str>, read: Option<&BTreeSet<String>>) -> Option<(Uuid, serde_json::Map<String, Value>)> {
    let (true, Some(id), Some(gen)) = (snap.build >= Build::V341, entry.id, entry.gen.checked_add(1)) else { return None };
    let parks_arrive = matches!(op, OpKind::Arrive(_)) && snap.build >= Build::V350 && state.is_some();
    if !(matches!(op, OpKind::Write(_) | OpKind::Remove(_)) || parks_arrive) || (state.is_none() && (entry.creates() || !entry.parked())) {
        return None;
    }
    let ends = match (state, read) {
        (None, Some(read)) => Some(read.clone()),
        _ => (state.is_none() || snap.overtaken(entry)).then(|| snap.ends_of(id)),
    };
    let Value::Object(mut fields) = entry.next_version(op, state, ends.as_ref()) else { return None };
    fields.insert("id".into(), json!(id));
    fields.insert("gen".into(), json!(gen));
    fields.insert("seq".into(), json!(entry.seq));
    let next = Entry::read_as(snap.build, Value::Object(fields.clone()), Under::VersionKey);
    let queued = next.op.as_ref()?;
    if !same_target(entry, &queued.op, state.is_some()) && !any_version_accepted() {
        return None;
    }
    Some((id, fields))
}

/// What a version may not change of its entry: its project, slot, `eid`, `row` and type, and
/// nothing of a `write` or a `remove` it parks. A park turns an `add_expense` into a creation of its
/// id and an `edit_expense` into a `write` of its row with no `eid`, each with its payload as
/// `intent`, a `delete_expense` into a `remove` of its row with no `eid`, and an `update_project` or
/// an `edit_project` into a `write` of the project row, all with no `base` and no `base_rev` (SPEC
/// 15.9.5).
fn same_target(entry: &Entry, next: &OpKind, parking: bool) -> bool {
    let Some(old) = entry.op.as_ref().map(|queued| &queued.op) else { return false };
    if let (OpKind::Arrive(own), OpKind::Arrive(n)) = (old, next) {
        return parking && own == n;
    }
    let expense = |project, eid, row| (project, Slot::Expense, eid, row);
    let (target, unbased) = match next {
        OpKind::Write(w) => ((w.project_id, w.slot, w.eid, w.row), w.base.is_none() && w.base_rev.is_none()),
        OpKind::Remove(r) => ((r.project_id, r.slot, r.eid, r.row), r.base.is_none() && r.base_rev.is_none()),
        _ => return false,
    };
    let converts = parking && unbased;
    match (old, next) {
        (OpKind::Write(w), OpKind::Write(n)) if parking => w == n,
        (OpKind::Remove(r), OpKind::Remove(n)) if parking => r == n,
        (OpKind::Write(w), OpKind::Write(_)) => target == (w.project_id, w.slot, w.eid, w.row),
        (OpKind::Remove(r), OpKind::Remove(_)) => target == (r.project_id, r.slot, r.eid, r.row),
        (OpKind::AddExpense(c), OpKind::Write(n)) => converts && n.intent == c.payload && target == expense(c.project_id, entry.id, None),
        (OpKind::EditExpense(e), OpKind::Write(n)) => converts && n.intent == e.payload && target == expense(e.project_id, None, Some(e.id.into())),
        (OpKind::DeleteExpense(d), OpKind::Remove(_)) => converts && target == expense(d.project_id, None, Some(d.id.into())),
        (OpKind::UpdateProject(p), OpKind::Write(_)) => converts && target == (p.id, Slot::Project, None, None),
        (OpKind::EditProject(p), OpKind::Write(_)) => converts && target == (p.project_id, Slot::Project, None, None),
        _ => false,
    }
}

#[cfg(test)]
thread_local! {
    /// `Broken::AnyVersionAccepted` of the model check: `write_version` keeps no target.
    pub static ACCEPT_ANY_VERSION: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
fn any_version_accepted() -> bool {
    ACCEPT_ANY_VERSION.with(std::cell::Cell::get)
}

#[cfg(not(test))]
fn any_version_accepted() -> bool {
    false
}

/// Storage read now, if it still has `id` live at generation `gen`: a snapshot read before a
/// request can be older than a discard, a landing or another version made since.
fn live_at(store: &mut dyn Store, build: Build, id: Uuid, gen: i64) -> Option<Snapshot> {
    let now = Snapshot::read_as(build, store);
    now.live(id).is_some_and(|v| v.gen == gen).then_some(now)
}

/// Q3, a discard by its user as 3.4.1 makes it: the `x` key at the generation storage holds live
/// now, read in the same step, rather than at the one a list shown earlier held. False when nothing
/// of `id` is live any more or its `x` key could not be written: nothing was discarded, and the
/// caller tells its user so. 3.4.0 discards with [`leave`].
pub fn discard_live(store: &mut dyn Store, build: Build, id: Uuid) -> bool {
    if build < Build::V341 {
        return false;
    }
    let now = Snapshot::read_as(build, store);
    match now.entries().into_iter().find(|e| e.id == Some(id)) {
        Some(live) => leave(store, &now, &live),
        None => false,
    }
}

fn names_eid(entry: &Entry, eid: Uuid) -> bool {
    match entry.op.as_ref().map(|q| &q.op) {
        Some(OpKind::Write(w)) => w.eid == Some(eid),
        Some(OpKind::Remove(r)) => r.eid == Some(eid),
        _ => false,
    }
}

/// An `a` key as read (F2, U1): its `seq`, the project the copy goes to, and the move it names
/// whole, the `remove` and the original's project and row, absent in a key written without them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Arrived {
    seq: Option<i64>,
    project: Option<Uuid>,
    of: Option<Uuid>,
    from: Option<Uuid>,
    row: Option<i64>,
}

/// How a copy left behind ended (U2): landed, or left at the `seq` of its `x` key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyEnd {
    Landed,
    Left { at: Option<i64> },
}

/// U2: a copy committed whose move's `remove` ended without landing, read from its `a` key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeftBehind {
    pub copy: Uuid,
    pub remove: Uuid,
    pub from: Uuid,
    pub row: i64,
    pub into: Uuid,
    pub copy_end: CopyEnd,
}

/// What the undo of a copy left behind wrote (U3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Undone {
    /// R' written and the `a` key removed.
    Queued,
    /// Storage no longer holds that copy left behind: nothing written.
    Moot,
    Storage,
}

/// U3, one storage step: storage read again holds the `a` key of `copy` and U2 holds; then
/// `copy_remove` (R') is written as `build` writes an entry, and the `a` key removed, so the undo is
/// made once.
pub fn undo_copy(store: &mut dyn Store, build: Build, copy: Uuid, copy_remove: &Value) -> Undone {
    let now = Snapshot::read_as(build, store);
    if !now.left_behind().iter().any(|l| l.copy == copy) {
        return Undone::Moot;
    }
    if !write_change_as(build, store, std::slice::from_ref(copy_remove)) {
        return Undone::Storage;
    }
    store.remove(&arrived_key(copy));
    Undone::Queued
}

/// U3: the `a` key of a copy left behind that is not to be undone, removed.
pub fn drop_arrived(store: &mut dyn Store, copy: Uuid) {
    store.remove(&arrived_key(copy));
}

/// What the commit of an `arrive` did (M4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Committed {
    Done,
    /// Storage no longer holds `copy` or its `remove` at the versions given, or the `remove` is
    /// parked or overtaken: nothing is written.
    Moot,
    Storage,
}

/// M4, from 3.5.0: one storage step. `copy` is still the live version drained, and the `remove` it
/// names in `of` is still live at the very version `remove` the look ran on (same key and
/// generation), naming it in `after`, not parked and not overtaken; then its `a` key is written, with
/// the project it goes to (F2), the `remove` and the original's project and row (U1). Written once:
/// one already stored is left as it is.
pub fn commit(store: &mut dyn Store, build: Build, copy: &Entry, remove: &Entry) -> Committed {
    let (true, Some(id), Some(of)) = (build >= Build::V350, copy.id, remove.id) else { return Committed::Moot };
    let now = Snapshot::read_as(build, store);
    let entries = now.entries();
    let at = |shown: &Entry| entries.iter().find(|e| e.id == shown.id && e.key == shown.key && e.gen == shown.gen);
    let (Some(live_copy), Some(live_remove)) = (at(copy), at(remove)) else { return Committed::Moot };
    if live_copy.of() != Some(of) || live_copy.parked() || live_remove.after != Some(id) || live_remove.parked() || now.overtaken(live_remove) {
        return Committed::Moot;
    }
    if now.committed(id) {
        return Committed::Done;
    }
    let value = json!({ "seq": next_seq(store), "project": live_copy.project, "of": of, "from": live_remove.project, "row": live_remove.row() });
    match store.set(&arrived_key(id), &value.to_string()) {
        true => Committed::Done,
        false => Committed::Storage,
    }
}

/// What a discard of a move's `remove` found in storage (M6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveDiscard {
    /// The `arrive` it names was live and not committed: its `x` key is written, and the `remove`
    /// leaves by Q3.
    CopyLeft,
    /// The `arrive` is committed: nothing is written.
    Committed,
    /// No live `arrive` names it: the `remove` is discarded as any entry.
    NoCopy,
    Failed,
}

/// M6, from 3.5.0: one storage step. While the `arrive` the `remove` `id` names in `after` is live
/// and not committed, the discard of that `remove` is the `arrive`'s `x` key.
pub fn discard_move(store: &mut dyn Store, build: Build, id: Uuid) -> MoveDiscard {
    if build < Build::V350 {
        return MoveDiscard::NoCopy;
    }
    let now = Snapshot::read_as(build, store);
    let entries = now.entries();
    let copy = entries.iter().find(|e| e.id == Some(id)).and_then(|remove| entries.iter().find(|c| c.id.is_some() && c.id == remove.after && c.of() == Some(id)));
    match copy {
        None => MoveDiscard::NoCopy,
        Some(copy) if copy.moving.is_some_and(|m| m.committed) => MoveDiscard::Committed,
        Some(copy) => match leave(store, &now, copy) {
            true => MoveDiscard::CopyLeft,
            false => MoveDiscard::Failed,
        },
    }
}

/// Q3: a device that forgets a project writes its `p` key, which ends every entry of it made before,
/// seen here or not; those seen here leave with their `x` key, so that what names them in `after`
/// still learns it once their keys are gone.
pub fn forget(store: &mut dyn Store, snap: &Snapshot, project: Uuid) -> bool {
    let seq = next_seq(store);
    if !store.set(&format!("{PREFIX}p.{project}.{seq}"), "{}") {
        return false;
    }
    let gone: Vec<Entry> = snap.versions.keys().filter_map(|id| snap.live(*id)).filter(|v| v.project == Some(project)).cloned().collect();
    gone.iter().all(|entry| leave(store, snap, entry))
}

/// Q3, after the device state was written without the project keys: a `z` key, then every key
/// under the prefix but the `o` keys and that `z` key, and the old key, and the kept entries (Q0).
/// A full store does not stop an erase: a `z` key is written once the rest is gone, under a new
/// `seq`, since another erase may have stored the first name meanwhile. The `p` and `z` keys
/// stored are read first (Q2), so the `seq` is above every one of them.
pub fn erase(store: &mut dyn Store) {
    store.set_kept(None);
    see_ends(store);
    let z = format!("{PREFIX}z.{}", next_seq(store));
    let marked = store.set(&z, "{}");
    for (key, _) in store.all() {
        if key != z && !matches!(parse_key(&key), Some(Key::Moved(_))) {
            store.remove(&key);
        }
    }
    store.remove(OLD_KEY);
    if !marked {
        let z = format!("{PREFIX}z.{}", next_seq(store));
        store.set(&z, "{}");
    }
}

/// What a move did (Q0).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Moved {
    Nothing,
    /// Every entry of the text read has its `o` key.
    Whole,
    /// A write after the stamps failed, or an element without a readable `id` stays: the next move
    /// goes on from there.
    Partly,
    /// A stamp could not be written, so no entry behind it was stamped (Q2d).
    Unstamped,
}

/// Q0: the entries of the new value of a `storage` event for the old key are kept: another tab's
/// write can replace that text before this tab has moved them. An event without a new value tells
/// that the key was removed, which only an erase does in any build, so the kept entries go.
pub fn receive_old_text(store: &mut dyn Store, text: Option<String>) {
    let Some(text) = text else { return store.set_kept(None) };
    let Ok(Value::Array(arrived)) = serde_json::from_str::<Value>(&text) else { return };
    let mut kept = kept_entries(store);
    let mut ids: HashSet<Uuid> = kept.iter().filter_map(|raw| uuid_in(raw.get("id"))).collect();
    for raw in arrived {
        if uuid_in(raw.get("id")).is_some_and(|id| ids.insert(id)) {
            kept.push(raw);
        }
    }
    store.set_kept((!kept.is_empty()).then(|| Value::Array(kept).to_string()));
}

fn kept_entries(store: &dyn Store) -> Vec<Value> {
    match store.kept().as_deref().map(serde_json::from_str::<Value>) {
        Some(Ok(Value::Array(kept))) => kept,
        _ => Vec::new(),
    }
}

/// Q0: the move reads the kept entries, then those of the old key. First the stamps, in that order,
/// up to the first that cannot be written; then, for each entry that has one, its `i` key, its `e`
/// key with the smallest stamp, its `o` key, a failed write leaving that entry, and those behind it
/// that name it in `after`, for the next move. Every entry read that has no `o` key yet is kept, the
/// others dropped. Once every element read is an entry with its `o` key, the key is emptied with
/// `[ ]` if it still holds what was read.
pub fn move_old(store: &mut dyn Store, snap: &Snapshot) -> Moved {
    let in_key = store.get(OLD_KEY);
    let held = match in_key.as_deref().map(serde_json::from_str::<Value>) {
        Some(Ok(Value::Array(held))) => held,
        _ => Vec::new(),
    };
    let kept = kept_entries(store);
    let old: Vec<&Value> = kept.iter().chain(&held).collect();
    if old.is_empty() {
        return Moved::Nothing;
    }
    let in_old: HashSet<Uuid> = old.iter().filter_map(|raw| uuid_in(raw.get("id"))).collect();
    let mut stamps: HashMap<Uuid, i64> = snap.stamps.clone();
    let mut unstamped = false;
    for id in old.iter().filter_map(|raw| uuid_in(raw.get("id"))) {
        if snap.knows(id) || stamps.contains_key(&id) {
            continue;
        }
        let seq = next_seq(store);
        if !store.set(&format!("{PREFIX}t.{id}.{seq}"), "{}") {
            unstamped = true;
            break;
        }
        stamps.insert(id, seq);
    }
    let mut every_one_moved = !unstamped;
    let mut done: HashSet<Uuid> = HashSet::new();
    let mut landed_before: HashSet<Uuid> = HashSet::new();
    let mut marked: HashSet<Uuid> = HashSet::new();
    let mut left: HashSet<Uuid> = HashSet::new();
    for raw in old.iter().copied() {
        let Some(id) = uuid_in(raw.get("id")) else {
            every_one_moved = false;
            continue;
        };
        if !done.insert(id) {
            continue;
        }
        if snap.knows(id) {
            let value = seq_value(store);
            if snap.moved.contains(&id) || store.set(&marker_key("o", id, None), &value) {
                marked.insert(id);
            } else {
                every_one_moved = false;
            }
            continue;
        }
        let after = uuid_in(raw.get("after"));
        let (Some(seq), Value::Object(fields), false) = (stamps.get(&id), raw, after.is_some_and(|a| left.contains(&a))) else {
            left.insert(id);
            every_one_moved = false;
            continue;
        };
        if let Some(after) = after.filter(|a| !in_old.contains(a) && !snap.knows(*a) && !landed_before.contains(a)) {
            let value = seq_value(store);
            if !store.set(&marker_key("i", after, None), &value) {
                left.insert(id);
                every_one_moved = false;
                continue;
            }
            landed_before.insert(after);
        }
        let mut fields = fields.clone();
        fields.insert("seq".into(), json!(seq));
        if !store.set(&entry_key(id), &Value::Object(fields).to_string()) {
            left.insert(id);
            every_one_moved = false;
            continue;
        }
        let value = seq_value(store);
        if store.set(&marker_key("o", id, None), &value) {
            marked.insert(id);
        } else {
            every_one_moved = false;
        }
    }
    let mut unmoved: Vec<Value> = Vec::new();
    for raw in &old {
        if uuid_in(raw.get("id")).is_some_and(|id| !marked.contains(&id) && done.remove(&id)) {
            unmoved.push((*raw).clone());
        }
    }
    store.set_kept((!unmoved.is_empty()).then(|| Value::Array(unmoved).to_string()));
    if unstamped {
        return Moved::Unstamped;
    }
    if !every_one_moved {
        return Moved::Partly;
    }
    if !held.is_empty() && store.get(OLD_KEY) == in_key {
        store.set(OLD_KEY, EMPTIED);
    }
    Moved::Whole
}

/// Q2d, Q2c: a handler moves the old key's entries it sees, then writes its own. Nothing of its own
/// is written only when the move could not write a stamp; no other write of the move stops it.
pub fn write_change(store: &mut dyn Store, entries: &[Value]) -> bool {
    let snap = Snapshot::read(store);
    move_old(store, &snap) != Moved::Unstamped && write_entries(store, entries)
}

/// [`write_change`] as `build` writes it. R0 for 3.4.1: an entry names another in `after` only as
/// the `remove` of a move, naming the creation written in the same call; anything else is refused
/// and nothing is written. So no entry names an entry still queued but a move's delete its add, and
/// a row whose creation is still queued is neither edited, removed nor moved.
pub fn write_change_as(build: Build, store: &mut dyn Store, entries: &[Value]) -> bool {
    r0_allows(build, entries) && write_change(store, entries)
}

/// Whether R0 lets `build` write `entries` together; every set under 3.4.0. From 3.5.0 (F3) an
/// entry names another in `after` only as a move's `remove` naming the `arrive` written in the same
/// call, and an `arrive` is written only with that `remove`, each naming the other, the `remove`
/// first (Q2d).
pub fn r0_allows(build: Build, entries: &[Value]) -> bool {
    if build < Build::V341 {
        return true;
    }
    match build < Build::V350 {
        true => only_moves_name(build, entries),
        false => only_moves_name_whole(entries),
    }
}

fn only_moves_name_whole(entries: &[Value]) -> bool {
    let read: Vec<Entry> = entries.iter().map(|raw| Entry::read_as(Build::V350, raw.clone(), Under::Elsewhere)).collect();
    let at = |id: Option<Uuid>| id.and_then(|id| read.iter().position(|e| e.id == Some(id)));
    read.iter().enumerate().all(|(i, entry)| {
        let remove = matches!(entry.op.as_ref().map(|q| &q.op), Some(OpKind::Remove(_)));
        let names_arrive = at(entry.after).is_some_and(|c| c > i && read[c].of() == entry.id);
        let named_by_remove = at(entry.of()).is_some_and(|r| r < i && read[r].after == entry.id && matches!(read[r].op.as_ref().map(|q| &q.op), Some(OpKind::Remove(_))));
        let arrive = raw_type(&entries[i]) == Some("arrive");
        (entry.after.is_none() || (remove && names_arrive)) && (!arrive || (named_by_remove && entry.op.is_some()))
    })
}

fn raw_type(raw: &Value) -> Option<&str> {
    raw.get("op").and_then(|op| op.get("type")).and_then(Value::as_str)
}

fn only_moves_name(build: Build, entries: &[Value]) -> bool {
    let created: HashSet<Uuid> =
        entries.iter().filter(|raw| Entry::read_as(build, (*raw).clone(), Under::Elsewhere).creates()).filter_map(|raw| uuid_in(raw.get("id"))).collect();
    entries.iter().all(|raw| match raw.get("after").filter(|a| !a.is_null()) {
        None => true,
        Some(after) => raw["op"]["type"] == "remove" && uuid_in(Some(after)).is_some_and(|a| created.contains(&a)),
    })
}

/// What any build may tidy (Q2a, Q2b, Q3): the `x` key of an entry that leaves by rule, then its
/// keys; every key that is not live or not the live version, an entry another tab's `p` key ended
/// getting its `x` key first; the stamps of an id once none of its `e` or `v` keys is stored, its
/// `o` key is, and one of its `l`, `x` or `s` keys is (Q0); and a marker older than 30 days once
/// no `e`, `v` or `t` key of its id is stored and no stored entry names it.
pub fn tidy(store: &mut dyn Store, snap: &Snapshot) {
    for entry in snap.entries().into_iter().filter(|e| e.status == Status::Leaves) {
        leave(store, snap, &entry);
    }
    for (id, versions) in &snap.versions {
        let live = snap.live(*id).map(|v| v.key.clone());
        let ended_by_p = versions
            .iter()
            .filter(|v| live.is_none() && !snap.covered(*id, v.gen) && !snap.erased.is_some_and(|z| v.seq <= z))
            .map(|v| v.gen)
            .max();
        if let Some(gen) = ended_by_p {
            let value = seq_value(store);
            if !store.set(&marker_key("x", *id, Some(gen)), &value) {
                continue;
            }
        }
        for version in versions.iter().filter(|v| Some(&v.key) != live.as_ref()) {
            store.remove(&version.key);
        }
    }
    for (id, key) in &snap.stamp_keys {
        let marked = snap.landed.contains_key(id) || snap.left.contains_key(id) || snap.replaced.contains_key(id);
        if !snap.versions.contains_key(id) && snap.moved.contains(id) && marked {
            store.remove(key);
        }
    }
    let named_after: HashSet<Uuid> = snap.versions.values().flatten().filter_map(|v| v.after).collect();
    let mut named: HashSet<Uuid> = named_after.iter().copied().chain(snap.versions.values().flatten().filter_map(Entry::of)).collect();
    let mut reached: Vec<Uuid> = named.iter().copied().collect();
    while let Some(id) = reached.pop() {
        for by in snap.replaced.get(&id).into_iter().flat_map(|m| m.values().flatten()) {
            if named.insert(*by) {
                reached.push(*by);
            }
        }
    }
    let old = store.now_ms().saturating_sub(MARKERS_KEPT_MS);
    for marker in &snap.markers {
        let stored = snap.versions.contains_key(&marker.id) || snap.stamps.contains_key(&marker.id);
        if marker.seq.is_some_and(|seq| seq < old) && !stored && !named.contains(&marker.id) {
            store.remove(&marker.key);
        }
    }
    for marker in &snap.arrived_markers {
        let stored = snap.knows(marker.id) || snap.stamps.contains_key(&marker.id);
        if marker.seq.is_some_and(|seq| seq < old) && !stored && !named_after.contains(&marker.id) {
            store.remove(&marker.key);
        }
    }
}

/// Q4: the first entry the replay may send. An entry not sent for a reason of its own (held, parked,
/// waiting, or one `blocked` names) stops the entries behind it for its project that are not about
/// another row; one whose project cannot be read stops every one behind it. An entry stopped only
/// by another stops nothing itself, so the stops never form a knot that no listed entry explains.
///
/// M2, from 3.5.0: an `arrive` not committed is sent only while the `remove` it names in `of`, met
/// earlier in the queue, waits on it alone: live, waiting, naming it in `after`, of a readable
/// project, not `blocked`, not overtaken and behind nothing. Otherwise it is skipped, stops nothing
/// and is not listed: that `remove`, or what stops it, explains it. One committed is sent as any
/// entry; one parked is never sent.
pub fn next_to_send(queue: &[Entry], mut blocked: impl FnMut(&Entry) -> bool) -> Option<usize> {
    let movers: HashSet<Uuid> = queue.iter().filter_map(|e| e.moving.map(|m| m.of)).collect();
    let mut waits_alone: HashMap<Uuid, bool> = HashMap::new();
    let mut stops: Vec<&Entry> = Vec::new();
    for (position, entry) in queue.iter().enumerate() {
        let behind = stops.iter().any(|s| s.project.is_none() || (s.project == entry.project && !s.about_another_row_than(entry)));
        if let Some(id) = entry.id.filter(|id| movers.contains(id)) {
            let alone = entry.status == Status::Waits && entry.project.is_some() && !entry.overtaken && !behind && !blocked(entry);
            waits_alone.insert(id, alone && entry.after.is_some());
        }
        let own_reason = entry.status != Status::Ready || entry.project.is_none() || blocked(entry);
        let skipped = match entry.moving {
            Some(moving) if !moving.committed && !own_reason => {
                let remove = queue[..position].iter().find(|r| r.id == Some(moving.of));
                let named = remove.is_some_and(|r| r.after == entry.id);
                !(named && waits_alone.get(&moving.of) == Some(&true))
            }
            _ => false,
        };
        if skipped {
            continue;
        }
        if !own_reason && !behind {
            return Some(position);
        }
        if own_reason {
            stops.push(entry);
        }
    }
    None
}

/// localStorage, or sessionStorage in the demo, under the keys of the prefix.
#[cfg(target_arch = "wasm32")]
pub struct DeviceStore(Option<web_sys::Storage>);

#[cfg(target_arch = "wasm32")]
impl Store for DeviceStore {
    fn get(&self, key: &str) -> Option<String> {
        self.0.as_ref()?.get_item(key).ok().flatten()
    }

    fn set(&mut self, key: &str, value: &str) -> bool {
        let Some(storage) = &self.0 else { return false };
        match storage.set_item(key, value) {
            Ok(()) => true,
            Err(e) => {
                dioxus::logger::tracing::error!("counted: write {key} failed ({} chars): {e:?}", value.len());
                false
            }
        }
    }

    fn remove(&mut self, key: &str) {
        if let Some(storage) = &self.0 {
            let _ = storage.remove_item(key);
        }
    }

    fn all(&self) -> Vec<(String, String)> {
        let Some(storage) = &self.0 else { return Vec::new() };
        let count = storage.length().unwrap_or(0);
        let keys: Vec<String> = (0..count).filter_map(|i| storage.key(i).ok().flatten()).filter(|k| k.starts_with(PREFIX)).collect();
        keys.into_iter().filter_map(|k| Some((k.clone(), storage.get_item(&k).ok().flatten()?))).collect()
    }

    fn now_ms(&self) -> i64 {
        js_sys::Date::now() as i64
    }

    fn seen_seq(&self) -> i64 {
        SEEN.with(|s| s.get())
    }

    fn saw_seq(&mut self, seq: i64) {
        SEEN.with(|s| s.set(s.get().max(seq)));
    }

    fn kept(&self) -> Option<String> {
        KEPT.with_borrow(Clone::clone)
    }

    fn set_kept(&mut self, text: Option<String>) {
        KEPT.set(text);
    }
}

thread_local! {
    static SEEN: std::cell::Cell<i64> = const { std::cell::Cell::new(0) };
    static KEPT: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

#[cfg(target_arch = "wasm32")]
pub fn device_store() -> DeviceStore {
    DeviceStore(super::persist::web_storage())
}

/// Runs `step` on the device store as one step. On the phone that is one read of the file and at
/// most one write of it, made at the end, or before the old key's file is written so that its
/// entries are stored before it is emptied (Q0). `None` when that write failed: nothing it did is
/// stored.
#[cfg(target_arch = "wasm32")]
pub fn in_one_step<T>(step: impl FnOnce(&mut dyn Store) -> T) -> Option<T> {
    Some(step(&mut device_store()))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn in_one_step<T>(step: impl FnOnce(&mut dyn Store) -> T) -> Option<T> {
    let _one_step = ONE_STEP.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut store = DeviceStore { staged: Some(DeviceStore::map()), dirty: false };
    let out = step(&mut store);
    store.flush().then_some(out)
}

/// On the phone: one file of the sealed store holding the same keys and values as one JSON object,
/// every change one synchronous step under `ONE_STEP`, the old key in its own file as before. A value
/// that is not a string is kept, and read as the JSON string of its text, which no build reads as an
/// entry: held (Q1).
#[cfg(not(target_arch = "wasm32"))]
pub struct DeviceStore {
    staged: Option<BTreeMap<String, Value>>,
    dirty: bool,
}

#[cfg(not(target_arch = "wasm32"))]
const QUEUE_FILE: &str = "counted_q";

#[cfg(not(target_arch = "wasm32"))]
static ONE_STEP: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(all(test, not(target_arch = "wasm32")))]
thread_local! {
    pub static FILE_WRITES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(not(target_arch = "wasm32"))]
fn as_stored(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        other => Value::String(other.to_string()).to_string(),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn write_file(map: &BTreeMap<String, Value>) -> bool {
    #[cfg(test)]
    FILE_WRITES.with(|w| w.set(w.get() + 1));
    super::persist::write_json(QUEUE_FILE, "offline queue", map)
}

#[cfg(not(target_arch = "wasm32"))]
impl DeviceStore {
    fn map() -> BTreeMap<String, Value> {
        super::persist::read_json(QUEUE_FILE)
    }

    fn change(&mut self, change: impl FnOnce(&mut BTreeMap<String, Value>)) -> bool {
        if let Some(staged) = self.staged.as_mut() {
            change(staged);
            self.dirty = true;
            return true;
        }
        let _one_step = ONE_STEP.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut map = Self::map();
        change(&mut map);
        write_file(&map)
    }

    fn flush(&mut self) -> bool {
        let Some(staged) = self.staged.as_ref().filter(|_| self.dirty) else { return true };
        let written = write_file(staged);
        self.dirty &= !written;
        written
    }

    fn read(&self) -> BTreeMap<String, Value> {
        self.staged.clone().unwrap_or_else(Self::map)
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Store for DeviceStore {
    fn get(&self, key: &str) -> Option<String> {
        if key == OLD_KEY {
            return Some(super::persist::read_json::<Value>(OLD_KEY)).filter(|v| !v.is_null()).map(|v| v.to_string());
        }
        self.read().get(key).map(as_stored)
    }

    fn set(&mut self, key: &str, value: &str) -> bool {
        if key == OLD_KEY {
            let Ok(value) = serde_json::from_str::<Value>(value) else { return false };
            return self.flush() && super::persist::write_json(OLD_KEY, "offline queue before 3.4.0", &value);
        }
        self.change(|map| {
            map.insert(key.to_string(), Value::String(value.to_string()));
        })
    }

    fn remove(&mut self, key: &str) {
        if key == OLD_KEY {
            if self.flush() {
                super::persist::remove_store(OLD_KEY);
            }
            return;
        }
        if self.staged.is_none() && !Self::map().contains_key(key) {
            return;
        }
        self.change(|map| {
            map.remove(key);
        });
    }

    fn all(&self) -> Vec<(String, String)> {
        self.read().iter().filter(|(k, _)| k.starts_with(PREFIX)).map(|(k, v)| (k.clone(), as_stored(v))).collect()
    }

    fn now_ms(&self) -> i64 {
        shared::time::DateTime::now_utc().unix_millis()
    }

    fn seen_seq(&self) -> i64 {
        SEEN.with(|s| s.get())
    }

    fn saw_seq(&mut self, seq: i64) {
        SEEN.with(|s| s.set(s.get().max(seq)));
    }

    fn kept(&self) -> Option<String> {
        KEPT.with_borrow(Clone::clone)
    }

    fn set_kept(&mut self, text: Option<String>) {
        KEPT.set(text);
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn device_store() -> DeviceStore {
    DeviceStore { staged: None, dirty: false }
}

/// Q3 on the phone: the erase removes the whole file, and the old key's.
#[cfg(not(target_arch = "wasm32"))]
pub fn erase_device() {
    let _one_step = ONE_STEP.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    KEPT.set(None);
    super::persist::remove_store(QUEUE_FILE);
    super::persist::remove_store(OLD_KEY);
}

/// Q3 on the web; the old key's quarantined copy goes with it, which shipped builds made when that
/// key did not parse.
#[cfg(target_arch = "wasm32")]
pub fn erase_device() {
    let mut store = device_store();
    erase(&mut store);
    super::persist::remove_store(OLD_KEY);
}

#[cfg(test)]
#[path = "queue_store_tests.rs"]
pub mod tests;

#[cfg(test)]
#[path = "queue_move_tests.rs"]
mod move_tests;
