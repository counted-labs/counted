use dioxus::prelude::*;
use crate::tid;
use shared::Friend;
use uuid::Uuid;

use super::person::PersonText;
use super::friends_store::FriendsStore;

#[derive(PartialEq, Props, Clone)]
pub struct FriendChecklistProps {
    pub friends: Vec<Friend>,
    pub selected: Signal<Vec<Uuid>>,
    pub disabled: bool,
}

/// One checkbox per friend. A friend with no public key cannot be sent a key, so their row is
/// shown disabled with "Not ready yet".
#[component]
pub fn FriendChecklist(props: FriendChecklistProps) -> Element {
    let mut selected = props.selected;
    let store = use_context::<FriendsStore>();
    let account = use_context::<Signal<Option<shared::Account>>>().read().as_ref().map(|a| a.id);
    let mut toggle = move |id: Uuid| {
        let mut list = selected.write();
        match list.iter().position(|x| *x == id) {
            Some(i) => {
                list.remove(i);
            }
            None => list.push(id),
        }
    };

    rsx! {
        ul { class: "list",
            for f in props.friends.iter() {
                {
                    let id = f.account_id;
                    let has_key = f.public_key.is_some();
                    let name = account.and_then(|a| store.name_of(a, &f.email));
                    rsx! {
                        li { class: "list-row items-center",
                            label { class: "flex items-start gap-3 cursor-pointer min-w-0 min-h-11",
                                input {
                                    r#type: "checkbox",
                                    class: "checkbox checkbox-primary checkbox-sm mt-0.5",
                                    disabled: !has_key || props.disabled,
                                    checked: selected().contains(&id),
                                    onchange: move |_| toggle(id),
                                }
                                PersonText { name, email: f.email.clone(), note: (!has_key).then(|| tid!("friends-no-key")) }
                            }
                        }
                    }
                }
            }
        }
    }
}
