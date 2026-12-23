//! The participant block shared by the create and the edit modal - see `docs/plans/friends.md` §11.

mod add_members_sheet;
pub mod participant_add;
mod participants_editor;
pub mod participant_write;
pub mod participants_service;
mod use_friend_list;

pub use add_members_sheet::AddMembersSheet;
pub use participants_editor::ParticipantsEditor;
pub use use_friend_list::{use_friend_list, use_my_display_name, FriendList};
