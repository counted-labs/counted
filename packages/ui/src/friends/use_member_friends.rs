use api::friends::friends_controller::friendships_in_project;
use dioxus::prelude::*;
use shared::{Account, FriendshipStatus, MemberFriendship};
use uuid::Uuid;

use crate::common::{error_message, Flash, LocalStorageState};
use crate::tid;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MemberRelation {
    Friend,
    Sent,
    Incoming(Uuid),
    Addable,
}

/// Where this account stands with each claimed participant of `project_id`, and the two actions
/// on it. Every answer is `None` signed out, without the account key, or while loading: the
/// request carries a label encrypted under that key.
#[derive(Clone, Copy)]
pub struct MemberFriends {
    project_id: Uuid,
    statuses: Resource<Option<Vec<MemberFriendship>>>,
    account_key: Signal<Option<[u8; 32]>>,
    flash: Signal<Option<Flash>>,
    ls_ctx: Signal<LocalStorageState>,
}

pub fn use_member_friends(project_id: Uuid) -> MemberFriends {
    let auth_ctx = use_context::<Signal<Option<Account>>>();
    let account_key = use_context::<Signal<Option<[u8; 32]>>>();
    let flash = use_context::<Signal<Option<Flash>>>();
    let statuses = use_resource(move || {
        let able = auth_ctx.read().is_some() && account_key.read().is_some();
        async move {
            if !able {
                return None;
            }
            crate::common::project_token::scope(project_id);
            Some(friendships_in_project(project_id).await.unwrap_or_default())
        }
    });
    MemberFriends { project_id, statuses, account_key, flash, ls_ctx: use_context() }
}

impl MemberFriends {
    pub fn relation(&self, user_id: i32) -> Option<MemberRelation> {
        let statuses = self.statuses.read();
        let found = statuses.as_ref()?.as_ref()?.iter().find(|s| s.user_id == user_id);
        Some(match found {
            None => MemberRelation::Addable,
            Some(s) => match (s.status, s.request_id) {
                (FriendshipStatus::Friend, _) => MemberRelation::Friend,
                (FriendshipStatus::Incoming, Some(id)) => MemberRelation::Incoming(id),
                (FriendshipStatus::Incoming, None) => MemberRelation::Addable,
                (FriendshipStatus::Sent, _) => MemberRelation::Sent,
            },
        })
    }

    pub fn friend_accounts(&self) -> Vec<Uuid> {
        let statuses = self.statuses.read();
        statuses.as_ref().and_then(|s| s.as_ref()).map(|s| s.iter().filter_map(|m| m.account_id).collect()).unwrap_or_default()
    }

    pub fn add(self, user_id: i32, name: String) {
        let Some(account_key) = (self.account_key)() else { return };
        let (project_id, mut statuses, mut flash) = (self.project_id, self.statuses, self.flash);
        spawn(async move {
            match super::friends_service::add_from_project(project_id, user_id, &name, &account_key).await {
                Ok(()) => {
                    flash.set(Some(Flash::ok(tid!("friends-request-sent"))));
                    statuses.restart();
                }
                Err(e) => flash.set(Some(Flash::err(error_message(&e)))),
            }
        });
    }

    pub fn accept(self, request_id: Uuid) {
        let (mut statuses, mut flash, ls_ctx) = (self.statuses, self.flash, self.ls_ctx);
        spawn(async move {
            match super::friends_service::accept(ls_ctx, request_id).await {
                Ok(()) => statuses.restart(),
                Err(e) => flash.set(Some(Flash::err(error_message(&e)))),
            }
        });
    }
}
