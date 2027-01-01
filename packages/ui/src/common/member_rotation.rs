//! Backlog 0.731 (c). Every copy made before the member hash (37.68 (c), 0.632) holds the plain
//! `member_id` of each anonymous membership of then, and the token-free leave route takes it. So a
//! device without an account moves each membership it cannot show to be newer than the hash to a
//! fresh id, silently: it joins under the new id on one sync and leaves with the old one on a sync
//! days later, so the pair reads as one member joining and another leaving
//! (docs/project-membership.md, "Rotating a member id").
//!
//! The new id is stored before its join goes, and becomes `anon_member_id` only once the server
//! took it: a crash at any point resumes on the next sync with the same id, so no id the server
//! holds is ever forgotten here. The same path draws a first membership.

use api::projects::projects_controller::{join_project, leave_project};
use dioxus::fullstack::Json;
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use shared::{JoinProject, LeaveProject};
use std::cell::Cell;
use uuid::Uuid;

use super::error_utils::is_project_gone_error;
use super::local_storage::{read_from_ls, write_to_ls, LocalStorageState};

const DAY_SECS: i64 = 24 * 60 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MemberRotation {
    /// The held `anon_member_id`, if any, may be in a copy made before the hash.
    #[default]
    Owed,
    /// Drawn and stored, its join not yet answered: `anon_member_id` is still the old one.
    Joining(Uuid),
    /// `anon_member_id` is the new id; `old` is left on a sync from `after` (Unix seconds) on.
    Leaving { old: Uuid, after: i64 },
    Done,
}

impl MemberRotation {
    pub fn is_owed(&self) -> bool {
        *self == MemberRotation::Owed
    }

    /// The id besides `anon_member_id` the server may hold for this device.
    pub fn pending(&self) -> Option<Uuid> {
        match self {
            Self::Joining(id) | Self::Leaving { old: id, .. } => Some(*id),
            Self::Owed | Self::Done => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Join(Uuid),
    Leave(Uuid),
}

/// What one sync draws, used only if the step needs it.
#[derive(Debug, Clone, Copy)]
struct Draw {
    now: i64,
    fresh: Uuid,
    delay: i64,
}

impl Draw {
    fn new() -> Self {
        let r = crate::crypto::generate_key();
        let spread = u32::from_le_bytes([r[0], r[1], r[2], r[3]]) as i64 % (7 * DAY_SECS);
        Draw { now: shared::time::DateTime::now_utc().unix_secs(), fresh: Uuid::new_v4(), delay: DAY_SECS + spread }
    }
}

trait Io {
    fn read(&self) -> LocalStorageState;
    fn write(&self, state: LocalStorageState) -> bool;
    async fn join(&self, project_id: Uuid, member_id: Uuid) -> Result<(), ServerFnError>;
    async fn leave(&self, project_id: Uuid, member_id: Uuid) -> Result<(), ServerFnError>;
}

struct Device(Signal<LocalStorageState>);

impl Io for Device {
    fn read(&self) -> LocalStorageState {
        read_from_ls()
    }

    fn write(&self, state: LocalStorageState) -> bool {
        let kept = write_to_ls(&state);
        if kept {
            let mut ls_ctx = self.0;
            ls_ctx.set(state);
        }
        kept
    }

    async fn join(&self, project_id: Uuid, member_id: Uuid) -> Result<(), ServerFnError> {
        super::project_token::scope(project_id);
        join_project(Json(JoinProject { project_id, member_id })).await
    }

    async fn leave(&self, project_id: Uuid, member_id: Uuid) -> Result<(), ServerFnError> {
        super::project_token::scope(project_id);
        leave_project(Json(leave_body(project_id, member_id))).await
    }
}

/// A rotation leave may ride with a session cookie this tab never saw, and a stray id's leave may go
/// signed in after the project was left here: neither must end an account's membership (0.738).
fn leave_body(project_id: Uuid, member_id: Uuid) -> LeaveProject {
    LeaveProject { project_id, member_id: Some(member_id), handle: None, member_only: true }
}

/// A rotation's join goes only while no account is signed in here, by `me()` and by the store,
/// which another tab's sign-in writes: sent beside a session cookie, it would tie the account to
/// the new id. The old id's leave waits for the same answer, so the pair stays a signed-out one. A first membership joins as soon as the key is held, as before.
/// The step, and whether it changed the store, which must then reach the disk before the step goes.
fn plan(state: &mut LocalStorageState, project_id: Uuid, draw: &Draw, signed_out: bool) -> Option<(Step, bool)> {
    let signed_out = signed_out && state.account_key.is_none();
    let entry = state.projects.iter_mut().find(|p| p.project_id == project_id)?;
    let first = entry.anon_member_id.is_none();
    match entry.member_rotation {
        MemberRotation::Joining(id) => (first || signed_out).then_some((Step::Join(id), false)),
        MemberRotation::Leaving { old, after } => (signed_out && draw.now >= after).then_some((Step::Leave(old), false)),
        MemberRotation::Done if !first => None,
        MemberRotation::Owed if !first && !signed_out => None,
        MemberRotation::Owed | MemberRotation::Done => {
            entry.member_rotation = MemberRotation::Joining(draw.fresh);
            Some((Step::Join(draw.fresh), true))
        }
    }
}

enum Joined {
    Recorded,
    Already,
    /// Left here meanwhile, or another tab drew another id: nothing would ever leave with this one.
    Stray { left_here: bool },
}

fn joined(state: &mut LocalStorageState, project_id: Uuid, id: Uuid, draw: &Draw) -> Joined {
    let Some(entry) = state.projects.iter_mut().find(|p| p.project_id == project_id) else { return Joined::Stray { left_here: true } };
    if entry.member_rotation == MemberRotation::Joining(id) {
        entry.member_rotation = match entry.anon_member_id.replace(id) {
            Some(old) if old != id => MemberRotation::Leaving { old, after: draw.now + draw.delay },
            _ => MemberRotation::Done,
        };
        return Joined::Recorded;
    }
    if entry.anon_member_id == Some(id) || entry.member_rotation.pending() == Some(id) {
        Joined::Already
    } else {
        Joined::Stray { left_here: false }
    }
}

fn settle(state: &mut LocalStorageState, project_id: Uuid, from: MemberRotation) {
    if let Some(entry) = state.projects.iter_mut().find(|p| p.project_id == project_id && p.member_rotation == from) {
        entry.member_rotation = MemberRotation::Done;
    }
}

/// One step for one project. True when it sent a request.
async fn step(io: &impl Io, project_id: Uuid, draw: Draw, signed_out: bool) -> bool {
    let mut state = io.read();
    let Some((next, changed)) = plan(&mut state, project_id, &draw, signed_out) else { return false };
    if changed && !io.write(state) {
        return false;
    }
    match next {
        Step::Join(id) => match io.join(project_id, id).await {
            Ok(()) => {
                let mut state = io.read();
                match joined(&mut state, project_id, id, &draw) {
                    Joined::Recorded => {
                        io.write(state);
                    }
                    Joined::Already => {}
                    Joined::Stray { left_here } => {
                        if left_here || (signed_out && state.account_key.is_none()) {
                            let _ = io.leave(project_id, id).await;
                        }
                    }
                }
            }
            Err(e) if is_project_gone_error(&e) => {
                let mut state = io.read();
                settle(&mut state, project_id, MemberRotation::Joining(id));
                io.write(state);
            }
            Err(_) => {}
        },
        Step::Leave(old) => match io.leave(project_id, old).await {
            Err(e) if !is_project_gone_error(&e) => {}
            _ => {
                let mut state = io.read();
                let from = state.projects.iter().find(|p| p.project_id == project_id).map(|p| p.member_rotation);
                if from.is_some_and(|r| matches!(r, MemberRotation::Leaving { old: o, .. } if o == old)) {
                    settle(&mut state, project_id, from.expect("checked"));
                    io.write(state);
                }
            }
        },
    }
    true
}

pub(super) fn signed_out() -> bool {
    known_signed_out() == Some(true)
}

/// `None` until `me()` has answered in this run; the demo is never signed out.
pub(super) fn known_signed_out() -> Option<bool> {
    if super::persist::is_demo() {
        return Some(false);
    }
    let answered = try_consume_context::<Signal<super::MeAnswered>>().is_some_and(|m| m.peek().0);
    answered.then(|| try_consume_context::<Signal<Option<shared::Account>>>().is_some_and(|a| a.peek().is_none()))
}

/// The membership step of a project's sync on a device without an account.
pub async fn on_sync(ls_ctx: Signal<LocalStorageState>, project_id: Uuid) {
    step(&Device(ls_ctx), project_id, Draw::new(), signed_out()).await;
}

thread_local! {
    static ROTATING: Cell<bool> = const { Cell::new(false) };
}

/// Leaving the page drops the task at an await, which the steps survive; the flag must not stay up.
struct Rotating;

impl Drop for Rotating {
    fn drop(&mut self) {
        ROTATING.set(false);
    }
}

/// The projects list's sync, signed out: one step for each membership still rotating, paced, so a
/// project nobody opens in the window is covered too.
pub async fn on_list_sync(ls_ctx: Signal<LocalStorageState>) {
    if !signed_out() || ROTATING.replace(true) {
        return;
    }
    let _rotating = Rotating;
    let due: Vec<Uuid> = read_from_ls()
        .projects
        .iter()
        .filter(|p| p.anon_member_id.is_some() && p.member_rotation != MemberRotation::Done)
        .filter(|p| !p.key_rotated || matches!(p.member_rotation, MemberRotation::Leaving { .. }))
        .map(|p| p.project_id)
        .collect();
    for project_id in due {
        if step(&Device(ls_ctx), project_id, Draw::new(), signed_out()).await {
            super::sleep(super::REQUEST_PACE_MS).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::local_storage::LocalStorageProject;
    use std::cell::RefCell;
    use std::collections::BTreeSet;
    use std::future::Future;
    use std::task::{Context, Poll, Waker};

    const P: Uuid = Uuid::from_u128(0xA);
    const OLD: Uuid = Uuid::from_u128(1);

    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Call {
        Join(Uuid),
        Leave(Uuid),
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Crash {
        BeforeJoinSent,
        AfterJoinLanded,
        AfterLeaveLanded,
    }

    type OnJoin = RefCell<Option<Box<dyn Fn(&Fake)>>>;

    #[derive(Default)]
    struct Fake {
        stored: RefCell<LocalStorageState>,
        server: RefCell<BTreeSet<Uuid>>,
        gone: Cell<bool>,
        full: Cell<bool>,
        crash: Cell<Option<Crash>>,
        crashed: Cell<bool>,
        calls: RefCell<Vec<Call>>,
        on_join: OnJoin,
    }

    fn gone() -> ServerFnError {
        ServerFnError::ServerError { message: shared::PROJECT_NOT_FOUND.into(), code: 404, details: None }
    }

    fn lost() -> ServerFnError {
        ServerFnError::new("connection lost")
    }

    impl Io for Fake {
        fn read(&self) -> LocalStorageState {
            self.stored.borrow().clone()
        }

        fn write(&self, state: LocalStorageState) -> bool {
            if self.crashed.get() || self.full.get() {
                return false;
            }
            *self.stored.borrow_mut() = state;
            true
        }

        async fn join(&self, _: Uuid, member_id: Uuid) -> Result<(), ServerFnError> {
            if self.crashed.get() {
                return Err(lost());
            }
            self.calls.borrow_mut().push(Call::Join(member_id));
            if let Some(f) = self.on_join.borrow().as_ref() {
                f(self);
            }
            if self.crash.get() == Some(Crash::BeforeJoinSent) {
                self.crashed.set(true);
                return Err(lost());
            }
            if self.gone.get() {
                return Err(gone());
            }
            self.server.borrow_mut().insert(member_id);
            if self.crash.get() == Some(Crash::AfterJoinLanded) {
                self.crashed.set(true);
                return Err(lost());
            }
            Ok(())
        }

        async fn leave(&self, _: Uuid, member_id: Uuid) -> Result<(), ServerFnError> {
            if self.crashed.get() {
                return Err(lost());
            }
            self.calls.borrow_mut().push(Call::Leave(member_id));
            self.server.borrow_mut().remove(&member_id);
            if self.crash.get() == Some(Crash::AfterLeaveLanded) {
                self.crashed.set(true);
                return Err(lost());
            }
            Ok(())
        }
    }

    fn holding(member: Option<Uuid>, rotation: MemberRotation) -> Fake {
        let fake = Fake::default();
        fake.stored.borrow_mut().projects.push(LocalStorageProject { project_id: P, anon_member_id: member, member_rotation: rotation, ..Default::default() });
        fake.server.borrow_mut().extend(member);
        fake
    }

    fn sync(fake: &Fake, now: i64, fresh: u128, signed_out: bool) -> bool {
        let draw = Draw { now, fresh: Uuid::from_u128(fresh), delay: 2 * DAY_SECS };
        let mut running = std::pin::pin!(step(fake, P, draw, signed_out));
        let Poll::Ready(sent) = running.as_mut().poll(&mut Context::from_waker(Waker::noop())) else { panic!("waited") };
        sent
    }

    fn restart(fake: &Fake) {
        fake.crash.set(None);
        fake.crashed.set(false);
    }

    fn entry(fake: &Fake) -> LocalStorageProject {
        fake.stored.borrow().projects.iter().find(|p| p.project_id == P).cloned().unwrap()
    }

    fn calls(fake: &Fake) -> Vec<Call> {
        fake.calls.borrow().clone()
    }

    fn server(fake: &Fake) -> Vec<Uuid> {
        fake.server.borrow().iter().copied().collect()
    }

    fn new(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    #[test]
    fn a_membership_from_before_the_hash_joins_a_fresh_id_and_keeps_the_old_one_on_that_sync() {
        let fake = holding(Some(OLD), MemberRotation::Owed);
        assert!(sync(&fake, 0, 7, true));
        assert_eq!(calls(&fake), vec![Call::Join(new(7))]);
        assert_eq!(server(&fake), vec![OLD, new(7)]);
        let e = entry(&fake);
        assert_eq!(e.anon_member_id, Some(new(7)));
        assert_eq!(e.member_rotation, MemberRotation::Leaving { old: OLD, after: 2 * DAY_SECS });
    }

    #[test]
    fn the_old_id_goes_on_a_later_sync_once_due_and_then_nothing_more() {
        let fake = holding(Some(OLD), MemberRotation::Owed);
        sync(&fake, 0, 7, true);
        assert!(!sync(&fake, 0, 8, true), "never on the same sync");
        assert!(!sync(&fake, DAY_SECS, 8, true), "not before its delay");
        assert!(sync(&fake, 2 * DAY_SECS, 8, true));
        assert_eq!(calls(&fake), vec![Call::Join(new(7)), Call::Leave(OLD)]);
        assert_eq!(server(&fake), vec![new(7)]);
        assert_eq!(entry(&fake).member_rotation, MemberRotation::Done);
        assert!(!sync(&fake, 30 * DAY_SECS, 9, true));
        assert_eq!(calls(&fake).len(), 2);
    }

    #[test]
    fn a_crash_before_the_join_reaches_the_server_resumes_with_the_same_id() {
        let fake = holding(Some(OLD), MemberRotation::Owed);
        fake.crash.set(Some(Crash::BeforeJoinSent));
        sync(&fake, 0, 7, true);
        assert_eq!(server(&fake), vec![OLD]);
        assert_eq!(entry(&fake).anon_member_id, Some(OLD));
        assert_eq!(entry(&fake).member_rotation, MemberRotation::Joining(new(7)));
        restart(&fake);
        sync(&fake, 0, 8, true);
        assert_eq!(calls(&fake), vec![Call::Join(new(7)), Call::Join(new(7))]);
        assert_eq!(server(&fake), vec![OLD, new(7)]);
        assert_eq!(entry(&fake).anon_member_id, Some(new(7)));
    }

    #[test]
    fn a_crash_after_the_join_landed_never_drops_the_new_id() {
        let fake = holding(Some(OLD), MemberRotation::Owed);
        fake.crash.set(Some(Crash::AfterJoinLanded));
        sync(&fake, 0, 7, true);
        assert_eq!(server(&fake), vec![OLD, new(7)]);
        assert_eq!(entry(&fake).member_rotation.pending(), Some(new(7)));
        restart(&fake);
        sync(&fake, 0, 8, true);
        assert_eq!(server(&fake), vec![OLD, new(7)]);
        assert_eq!(entry(&fake).anon_member_id, Some(new(7)));
        assert_eq!(entry(&fake).member_rotation, MemberRotation::Leaving { old: OLD, after: 2 * DAY_SECS });
    }

    #[test]
    fn a_crash_after_the_leave_landed_leaves_again_and_settles() {
        let fake = holding(Some(OLD), MemberRotation::Owed);
        sync(&fake, 0, 7, true);
        fake.crash.set(Some(Crash::AfterLeaveLanded));
        sync(&fake, 2 * DAY_SECS, 8, true);
        assert_eq!(server(&fake), vec![new(7)]);
        assert_eq!(entry(&fake).member_rotation, MemberRotation::Leaving { old: OLD, after: 2 * DAY_SECS });
        restart(&fake);
        sync(&fake, 2 * DAY_SECS, 8, true);
        assert_eq!(server(&fake), vec![new(7)]);
        assert_eq!(entry(&fake).member_rotation, MemberRotation::Done);
    }

    #[test]
    fn a_store_that_cannot_record_the_new_id_sends_no_join() {
        let fake = holding(Some(OLD), MemberRotation::Owed);
        fake.full.set(true);
        assert!(!sync(&fake, 0, 7, true));
        assert!(calls(&fake).is_empty());
        assert_eq!(entry(&fake).member_rotation, MemberRotation::Owed);
    }

    #[test]
    fn a_project_already_gone_settles_without_a_leave() {
        let fake = holding(Some(OLD), MemberRotation::Owed);
        fake.gone.set(true);
        sync(&fake, 0, 7, true);
        assert_eq!(entry(&fake).member_rotation, MemberRotation::Done);
        assert_eq!(entry(&fake).anon_member_id, Some(OLD));
        assert!(!sync(&fake, 30 * DAY_SECS, 8, true));
        assert_eq!(calls(&fake), vec![Call::Join(new(7))]);
    }

    #[test]
    fn a_project_a_copy_emptied_in_the_window_has_a_member_again() {
        let fake = holding(Some(OLD), MemberRotation::Owed);
        fake.server.borrow_mut().clear();
        sync(&fake, 0, 7, true);
        assert_eq!(server(&fake), vec![new(7)]);
        sync(&fake, 2 * DAY_SECS, 8, true);
        assert_eq!(server(&fake), vec![new(7)]);
        assert_eq!(entry(&fake).member_rotation, MemberRotation::Done);
    }

    #[test]
    fn the_old_id_waits_while_an_account_is_signed_in_here() {
        let fake = holding(Some(OLD), MemberRotation::Owed);
        sync(&fake, 0, 7, true);
        assert!(!sync(&fake, 3 * DAY_SECS, 8, false));
        fake.stored.borrow_mut().account_key = Some("a2V5".into());
        assert!(!sync(&fake, 3 * DAY_SECS, 8, true), "another tab signed in");
        assert_eq!(server(&fake), vec![OLD, new(7)]);
        fake.stored.borrow_mut().account_key = None;
        assert!(sync(&fake, 3 * DAY_SECS, 8, true));
        assert_eq!(server(&fake), vec![new(7)]);
    }

    #[test]
    fn a_membership_from_before_the_hash_waits_until_this_device_is_known_signed_out() {
        let fake = holding(Some(OLD), MemberRotation::Owed);
        assert!(!sync(&fake, 0, 7, false));
        fake.crash.set(Some(Crash::BeforeJoinSent));
        sync(&fake, 0, 7, true);
        restart(&fake);
        assert!(!sync(&fake, 0, 8, false), "a pending rotation join waits too");
        assert_eq!(calls(&fake), vec![Call::Join(new(7))]);
        assert_eq!(entry(&fake).anon_member_id, Some(OLD));
    }

    #[test]
    fn a_first_membership_is_drawn_stored_then_joined_and_is_not_rotated() {
        let fake = holding(None, MemberRotation::Owed);
        sync(&fake, 0, 7, false);
        assert_eq!(entry(&fake).anon_member_id, Some(new(7)));
        assert_eq!(entry(&fake).member_rotation, MemberRotation::Done);
        assert!(!sync(&fake, 30 * DAY_SECS, 8, true));
        assert_eq!(calls(&fake), vec![Call::Join(new(7))]);
    }

    #[test]
    fn a_membership_with_no_entry_here_joins_nothing() {
        let fake = Fake::default();
        assert!(!sync(&fake, 0, 7, true));
        assert!(calls(&fake).is_empty());
    }

    #[test]
    fn a_join_that_lands_after_the_project_was_left_here_is_left_at_once() {
        let fake = holding(Some(OLD), MemberRotation::Owed);
        *fake.on_join.borrow_mut() = Some(Box::new(|f: &Fake| f.stored.borrow_mut().projects.clear()));
        sync(&fake, 0, 7, true);
        assert_eq!(calls(&fake), vec![Call::Join(new(7)), Call::Leave(new(7))]);
        assert!(!server(&fake).contains(&new(7)));
    }

    #[test]
    fn a_stray_join_from_another_tab_is_left_only_signed_out() {
        for signed_out in [true, false] {
            let fake = holding(None, MemberRotation::Owed);
            *fake.on_join.borrow_mut() = Some(Box::new(|f: &Fake| f.stored.borrow_mut().projects[0].member_rotation = MemberRotation::Joining(new(9))));
            sync(&fake, 0, 7, signed_out);
            assert_eq!(calls(&fake).contains(&Call::Leave(new(7))), signed_out);
            assert_eq!(entry(&fake).member_rotation, MemberRotation::Joining(new(9)));
        }
    }

    #[test]
    fn whatever_step_a_crash_cuts_every_id_the_server_holds_is_recorded_here_and_it_ends_with_one() {
        for crash in [Crash::BeforeJoinSent, Crash::AfterJoinLanded, Crash::AfterLeaveLanded] {
            for at in 0..4 {
                let fake = holding(Some(OLD), MemberRotation::Owed);
                for round in 0..8 {
                    if round == at {
                        fake.crash.set(Some(crash));
                    }
                    sync(&fake, round as i64 * DAY_SECS, 100 + round as u128, true);
                    let e = entry(&fake);
                    for id in server(&fake) {
                        assert!(e.anon_member_id == Some(id) || e.member_rotation.pending() == Some(id), "{crash:?} at {at}: {id} unrecorded");
                    }
                    restart(&fake);
                }
                let e = entry(&fake);
                assert_eq!(e.member_rotation, MemberRotation::Done, "{crash:?} at {at}");
                assert_eq!(server(&fake), vec![e.anon_member_id.unwrap()], "{crash:?} at {at}");
                let joins = calls(&fake).iter().position(|c| matches!(c, Call::Join(_))).unwrap();
                let leaves = calls(&fake).iter().position(|c| *c == Call::Leave(OLD)).unwrap();
                assert!(joins < leaves);
            }
        }
    }

    #[test]
    fn a_rotation_leave_body_is_member_only() {
        let leave = leave_body(P, OLD);
        assert_eq!((leave.project_id, leave.member_id, leave.member_only), (P, Some(OLD), true));
        assert!(leave.handle.is_none());
    }

    #[test]
    fn an_entry_from_before_this_field_reads_as_owed_and_writes_nothing_new() {
        let entry: LocalStorageProject = serde_json::from_str(&format!(r#"{{"project_id":"{P}","user_id":null,"anon_member_id":"{OLD}"}}"#)).unwrap();
        assert_eq!(entry.member_rotation, MemberRotation::Owed);
        assert!(!serde_json::to_string(&entry).unwrap().contains("member_rotation"));
    }
}
