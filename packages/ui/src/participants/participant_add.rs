use dioxus::prelude::*;
use shared::{Account, EditableProject, HistoryAction, HistoryContext, HistoryEntity, HistoryPayload, User, UserPayload};
use uuid::Uuid;

use super::participants_service::{same_name, DraftParticipant};
use crate::common::{error_message, update_project_fresh, InviteRetry, LocalStorageState};
use crate::entity_ids::{add_participants, decrypt_row, new_participants, sealed_history_once, DrawnIds};
use crate::friends::friends_service::{invite_each, sender, Invitee};
use crate::tid;

/// The stored project row written again only to carry a save's history entry.
pub fn touch(project_id: Uuid, history: Option<HistoryContext>) -> EditableProject {
    EditableProject {
        claim_secret_hash: None,
        id: project_id,
        payload: None,
        status: None,
        history,
        expected_iv: None,
        notify_closed: false,
        expected_rev: None,
    }
}

/// Each friend draft with the row created for it, so the invitation names that participant.
pub fn invitees(key: &[u8; 32], drafts: &[DraftParticipant], created: &[User]) -> Vec<Invitee> {
    drafts
        .iter()
        .filter_map(|d| {
            let friend = d.friend.clone()?;
            let row = created.iter().find(|u| {
                decrypt_row::<UserPayload>(key, &u.payload).map(|p| same_name(&p.name, &d.name)).unwrap_or(false)
            });
            Some(Invitee::of(friend, key, row))
        })
        .collect()
}

/// Modifier le projet's add, from the Membres sheet (docs/plans/members-add.md): the history
/// entry on the project row, the participants, then one invitation per friend.
#[derive(Clone, Copy)]
pub struct AddMembers {
    pub busy: Signal<bool>,
    pub error: Signal<Option<String>>,
    project_id: Uuid,
    key: [u8; 32],
    history_written: Signal<bool>,
    history_ids: Signal<DrawnIds>,
    participant_ids: Signal<DrawnIds>,
    ls_ctx: Signal<LocalStorageState>,
    auth_ctx: Signal<Option<Account>>,
    account_key: Signal<Option<[u8; 32]>>,
    invite_retry: Signal<Option<InviteRetry>>,
}

pub fn use_add_members(project_id: Uuid, key: [u8; 32]) -> AddMembers {
    AddMembers {
        busy: use_signal(|| false),
        error: use_signal(|| None),
        project_id,
        key,
        history_written: use_signal(|| false),
        history_ids: use_signal(DrawnIds::default),
        participant_ids: use_signal(DrawnIds::default),
        ls_ctx: use_context(),
        auth_ctx: use_context(),
        account_key: use_context(),
        invite_retry: use_context(),
    }
}

impl AddMembers {
    pub fn save(mut self, mut drafts: Signal<Vec<DraftParticipant>>, project_name: String, on_added: EventHandler<usize>) {
        let current = drafts();
        if current.is_empty() || (self.busy)() {
            return;
        }
        let (project_id, key) = (self.project_id, self.key);
        let names: Vec<String> = current.iter().map(|d| d.name.clone()).collect();
        let actor_user_id = self.ls_ctx.read().projects.iter().find(|p| p.project_id == project_id).and_then(|p| p.user_id);
        let history = sealed_history_once(
            &key,
            HistoryPayload {
                summary: tid!("history-project-edited", name: project_name),
                actor_user_id,
                action: Some(HistoryAction::Updated),
                entity: Some(HistoryEntity::Project),
                entity_id: None,
                extra: Default::default(),
            },
            &mut self.history_ids.write(),
        )
        .ok();
        let creatables = match new_participants(&key, project_id, &names, &mut self.participant_ids.write()) {
            Ok(v) => v,
            Err(e) => {
                self.error.set(Some(e));
                return;
            }
        };
        let from = self
            .auth_ctx
            .read()
            .as_ref()
            .zip((self.account_key)())
            .and_then(|(a, k)| sender(a, &k, &self.ls_ctx.peek()));
        self.busy.set(true);
        self.error.set(None);
        spawn(async move {
            if !*self.history_written.peek() {
                if let Err(e) = update_project_fresh(project_id, |_| Ok(touch(project_id, history.clone()))).await {
                    self.error.set(Some(error_message(&e)));
                    self.busy.set(false);
                    return;
                }
                self.history_written.set(true);
                self.history_ids.set(DrawnIds::default());
            }
            let created = match add_participants(&key, creatables).await {
                Ok(users) => users,
                Err(e) => {
                    self.error.set(Some(error_message(&e)));
                    self.busy.set(false);
                    return;
                }
            };
            self.participant_ids.set(DrawnIds::default());
            drafts.write().clear();
            let invited = invitees(&key, &current, &created);
            if !invited.is_empty() {
                let unsent = invite_each(project_id, &invited, from, &key).await;
                if !unsent.is_empty() {
                    self.invite_retry.set(Some(InviteRetry { project_id, unsent }));
                }
            }
            self.busy.set(false);
            on_added.call(created.len());
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_fixtures::{make_user, TEST_KEY};
    use shared::Friend;

    fn friend(email: &str) -> Friend {
        Friend { id: Uuid::new_v4(), account_id: Uuid::new_v4(), email: email.into(), public_key: None, kem_public_key: None }
    }

    #[test]
    fn each_friend_draft_is_invited_to_the_row_created_under_its_name() {
        let drafts = vec![
            DraftParticipant { name: "Noé".into(), friend: Some(friend("noe@example.org")) },
            DraftParticipant { name: "Marc".into(), friend: None },
        ];
        let created = vec![make_user(&TEST_KEY, 7, "Marc"), make_user(&TEST_KEY, 8, "noé")];
        let invited = invitees(&TEST_KEY, &drafts, &created);
        assert_eq!(invited.len(), 1, "a guest gets no invitation");
        assert_eq!(invited[0].friend.email, "noe@example.org");
        assert_eq!(invited[0].user_id, Some(8));
    }

    #[test]
    fn a_friend_whose_row_did_not_come_back_is_still_invited_unbound() {
        let drafts = vec![DraftParticipant { name: "Inès".into(), friend: Some(friend("ines@example.org")) }];
        let invited = invitees(&TEST_KEY, &drafts, &[]);
        assert_eq!(invited.len(), 1);
        assert_eq!((invited[0].user_id, invited[0].participant), (None, None));
    }

    #[test]
    fn the_touch_carries_only_the_history() {
        let id = Uuid::from_u128(3);
        let t = touch(id, None);
        assert_eq!((t.id, t.payload.is_none(), t.status.is_none(), t.expected_iv.is_none()), (id, true, true, true));
    }
}
