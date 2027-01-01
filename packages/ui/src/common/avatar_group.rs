use dioxus::prelude::*;
use shared::User;

use crate::common::avatar::SizeClass;
use crate::common::{initials, user_color_class, Avatar};
use crate::decrypted::user_name_opt;

#[derive(PartialEq, Props, Clone)]
pub struct AvatarGroupProps {
    users: Vec<User>,
    #[props(default)]
    encryption_key: Option<[u8; 32]>,
    #[props(default = 4)]
    pub max: usize,
    #[props(default = SizeClass::W8)]
    size: SizeClass,
}

#[component]
pub fn AvatarGroup(props: AvatarGroupProps) -> Element {
    let shown: Vec<&User> = props.users.iter().take(props.max).collect();
    let overflow = props.users.len().saturating_sub(props.max);
    let size = props.size;
    let everyone = props
        .users
        .iter()
        .map(|u| user_name_opt(props.encryption_key.as_ref(), u))
        .collect::<Vec<_>>()
        .join(", ");

    rsx! {
        div { class: "avatar-group -space-x-1.5", role: "img", aria_label: "{everyone}",
            for user in shown {
                {
                    let name = user_name_opt(props.encryption_key.as_ref(), user);
                    rsx! {
                        Avatar {
                            initials: initials(&name),
                            color_class: user_color_class(user.id).to_string(),
                            size,
                        }
                    }
                }
            }
            if overflow > 0 {
                div { class: "avatar avatar-placeholder",
                    div { class: "{size.as_class()} bg-base-200 text-base-content/70 rounded-full ring-2 ring-base-100",
                        span { class: "font-medium", "+{overflow}" }
                    }
                }
            }
        }
    }
}
