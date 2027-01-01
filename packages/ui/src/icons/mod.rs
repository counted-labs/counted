use dioxus::prelude::*;

// Icon sizes, named after where they are used. Every icon takes an optional
// `size` prop that defaults to `ICON_ACTION`, in px at the default text size: it is drawn in
// rem so it grows with Dynamic Type, as the text beside it does.

fn rem(px: u32) -> String {
    format!("{}rem", px as f32 / 16.0)
}

/// Bottom navigation dock - large touch targets.
pub const ICON_NAV: u32 = 26;
/// Page header / navbar actions (back, settings, history).
pub const ICON_HEADER: u32 = 22;
/// Buttons, form fields, list rows. Default.
pub const ICON_ACTION: u32 = 20;
/// Inline with text (alerts, badges, timeline bullets).
pub const ICON_INLINE: u32 = 16;

#[component]
pub fn BackArrowIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            polyline { points: "15 18 9 12 15 6" }
        }
    }
}

#[component]
pub fn ChevronRightIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            polyline { points: "9 18 15 12 9 6" }
        }
    }
}

#[component]
pub fn RightArrowIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            polyline { points: "12 18 18 12 6 12 18 12 12 6" }
        }
    }
}

#[component]
pub fn TrashIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { stroke: "none", d: "M0 0h24v24H0z", fill: "none" }
            path { d: "M4 7l16 0" }
            path { d: "M10 11l0 6" }
            path { d: "M14 11l0 6" }
            path { d: "M5 7l1 12a2 2 0 0 0 2 2h8a2 2 0 0 0 2 -2l1 -12" }
            path { d: "M9 7v-3a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v3" }
        }
    }
}

#[component]
pub fn SettingsIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z" }
            circle { cx: "12", cy: "12", r: "3" }
        }
    }
}

#[component]
pub fn BurgerIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M3 12h18M3 6h18M3 18h18" }
        }
    }
}

#[component]
pub fn DollarIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            path {
                fill_rule: "evenodd",
                clip_rule: "evenodd",
                d: "M12 2.75C6.89137 2.75 2.75 6.89137 2.75 12C2.75 17.1086 6.89137 21.25 12 21.25C17.1086 21.25 21.25 17.1086 21.25 12C21.25 6.89137 17.1086 2.75 12 2.75ZM1.25 12C1.25 6.06294 6.06294 1.25 12 1.25C17.9371 1.25 22.75 6.06294 22.75 12C22.75 17.9371 17.9371 22.75 12 22.75C6.06294 22.75 1.25 17.9371 1.25 12ZM12 5.25C12.4142 5.25 12.75 5.58579 12.75 6V6.31673C14.3804 6.60867 15.75 7.83361 15.75 9.5C15.75 9.91421 15.4142 10.25 15 10.25C14.5858 10.25 14.25 9.91421 14.25 9.5C14.25 8.82154 13.6859 8.10339 12.75 7.84748V11.3167C14.3804 11.6087 15.75 12.8336 15.75 14.5C15.75 16.1664 14.3804 17.3913 12.75 17.6833V18C12.75 18.4142 12.4142 18.75 12 18.75C11.5858 18.75 11.25 18.4142 11.25 18V17.6833C9.61957 17.3913 8.25 16.1664 8.25 14.5C8.25 14.0858 8.58579 13.75 9 13.75C9.41421 13.75 9.75 14.0858 9.75 14.5C9.75 15.1785 10.3141 15.8966 11.25 16.1525V12.6833C9.61957 12.3913 8.25 11.1664 8.25 9.5C8.25 7.83361 9.61957 6.60867 11.25 6.31673V6C11.25 5.58579 11.5858 5.25 12 5.25ZM11.25 7.84748C10.3141 8.10339 9.75 8.82154 9.75 9.5C9.75 10.1785 10.3141 10.8966 11.25 11.1525V7.84748ZM12.75 12.8475V16.1525C13.6859 15.8966 14.25 15.1785 14.25 14.5C14.25 13.8215 13.6859 13.1034 12.75 12.8475Z",
                fill: "currentColor",
            }
        }
    }
}

#[component]
pub fn PlusIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M12 5v14M5 12h14" }
        }
    }
}

#[component]
pub fn MinusIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M5 12h14" }
        }
    }
}

/// The open state of a control whose closed state is `PlusIcon` - same stroke weight on purpose,
/// so the two do not appear to change thickness when a FAB toggles between them.
#[component]
pub fn CloseIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M18 6 6 18M6 6l12 12" }
        }
    }
}

#[component]
pub fn SearchIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            circle { cx: "11", cy: "11", r: "7" }
            path { d: "m20 20-3.5-3.5" }
        }
    }
}

#[component]
pub fn WalletIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M3 7a2 2 0 0 1 2-2h13v4" }
            path { d: "M3 7v11a2 2 0 0 0 2 2h15V9H5a2 2 0 0 1-2-2" }
            circle { cx: "16", cy: "14.5", r: "1" }
        }
    }
}

#[component]
pub fn PencilIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M17 3a2.85 2.85 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z" }
        }
    }
}

#[component]
pub fn FolderIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z" }
        }
    }
}

#[component]
pub fn HistoryIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" }
            path { d: "M3 3v5h5" }
            path { d: "M12 7v5l4 2" }
        }
    }
}

#[component]
pub fn HomeIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M3 9.5 12 3l9 6.5" }
            path { d: "M5 10v10a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V10" }
            path { d: "M9 21v-6h6v6" }
        }
    }
}

#[component]
pub fn LockIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            rect { x: "3", y: "11", width: "18", height: "11", rx: "2" }
            path { d: "M7 11V7a5 5 0 0 1 10 0v4" }
        }
    }
}

#[component]
pub fn ChartIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            class: "icon icon-tabler icons-tabler-outline icon-tabler-chart-pie-2",
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M0 0h24v24H0z", fill: "none", stroke: "none" }
            path { d: "M12 3v9h9" }
            path { d: "M3 12a9 9 0 1 0 18 0a9 9 0 1 0 -18 0" }
        }
    }
}

#[component]
pub fn LinkIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71" }
            path { d: "M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71" }
        }
    }
}

#[component]
pub fn ShareIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            circle { cx: "18", cy: "5", r: "3" }
            circle { cx: "6", cy: "12", r: "3" }
            circle { cx: "18", cy: "19", r: "3" }
            line { x1: "8.59", y1: "13.51", x2: "15.42", y2: "17.49" }
            line { x1: "15.41", y1: "6.51", x2: "8.59", y2: "10.49" }
        }
    }
}

#[component]
pub fn ImportIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M12 3v12" }
            path { d: "m8 11 4 4 4-4" }
            path { d: "M8 5H4a2 2 0 0 0-2 2v10a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2h-4" }
        }
    }
}

/// The Scan-a-receipt trigger. Same stroke weight as `PlusIcon`, which it sits beside.
#[component]
pub fn CameraIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { stroke: "none", d: "M0 0h24v24H0z", fill: "none" }
            path { d: "M5 7h1a2 2 0 0 0 2 -2a1 1 0 0 1 1 -1h6a1 1 0 0 1 1 1a2 2 0 0 0 2 2h1a2 2 0 0 1 2 2v9a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-9a2 2 0 0 1 2 -2" }
            path { d: "M12 17a3 3 0 1 0 0 -6a3 3 0 0 0 0 6" }
        }
    }
}

/// The "choose a photo" scan action, drawn to match `CameraIcon` beside it.
#[component]
pub fn PhotoIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { stroke: "none", d: "M0 0h24v24H0z", fill: "none" }
            path { d: "M15 8h.01" }
            path { d: "M3 6a3 3 0 0 1 3 -3h12a3 3 0 0 1 3 3v12a3 3 0 0 1 -3 3h-12a3 3 0 0 1 -3 -3z" }
            path { d: "M3 16l5 -5c.928 -.893 2.072 -.893 3 0l5 5" }
            path { d: "M14 14l1 -1c.928 -.893 2.072 -.893 3 0l3 3" }
        }
    }
}

#[component]
pub fn BellIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9" }
            path { d: "M13.73 21a2 2 0 0 1-3.46 0" }
        }
    }
}

#[component]
pub fn CheckIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "m5 12 5 5 9-10" }
        }
    }
}

#[component]
pub fn ClockIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            circle { cx: "12", cy: "12", r: "9" }
            path { d: "M12 7v5l3 2" }
        }
    }
}

#[component]
pub fn CalendarIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            rect { x: "4", y: "5", width: "16", height: "15", rx: "2" }
            path { d: "M4 10h16M9 3v4M15 3v4" }
        }
    }
}

#[component]
pub fn SendIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M21 3 10 14" }
            path { d: "M21 3 14 21l-4-7-7-4 18-7z" }
        }
    }
}

#[component]
pub fn UsersIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            circle { cx: "9", cy: "8", r: "3.5" }
            path { d: "M2.5 20c0-3.5 3-5.5 6.5-5.5s6.5 2 6.5 5.5" }
            path { d: "M16 4.6a3.5 3.5 0 0 1 0 6.8" }
            path { d: "M18.5 14.8c1.8.7 3 2.4 3 5.2" }
        }
    }
}

#[component]
pub fn UserPlusIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            circle { cx: "10", cy: "8", r: "4" }
            path { d: "M3 21c0-4 3-6 7-6 1.5 0 2.8.3 3.9.8" }
            path { d: "M19 14v6M16 17h6" }
        }
    }
}

#[component]
pub fn RepeatIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "m17 2 4 4-4 4" }
            path { d: "M3 11v-1a4 4 0 0 1 4-4h14" }
            path { d: "m7 22-4-4 4-4" }
            path { d: "M21 13v1a4 4 0 0 1-4 4H3" }
        }
    }
}

#[component]
pub fn TransferIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M4 8h14" }
            path { d: "m14 4 4 4-4 4" }
            path { d: "M20 16H6" }
            path { d: "m10 20-4-4 4-4" }
        }
    }
}

#[component]
pub fn MoreIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            circle { cx: "5", cy: "12", r: "1" }
            circle { cx: "12", cy: "12", r: "1" }
            circle { cx: "19", cy: "12", r: "1" }
        }
    }
}

#[component]
pub fn ArchiveIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            rect { x: "2", y: "3", width: "20", height: "5", rx: "1" }
            path { d: "M4 8v11a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8" }
            path { d: "M10 12h4" }
        }
    }
}

#[component]
pub fn DownloadIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" }
            path { d: "m7 10 5 5 5-5" }
            path { d: "M12 15V3" }
        }
    }
}

#[component]
pub fn LogOutIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4" }
            path { d: "m16 17 5-5-5-5" }
            path { d: "M21 12H9" }
        }
    }
}

#[component]
pub fn SmartphoneIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            rect { x: "5", y: "2", width: "14", height: "20", rx: "2" }
            path { d: "M12 18h.01" }
        }
    }
}

#[component]
pub fn UndoIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M9 14 4 9l5-5" }
            path { d: "M4 9h10.5a5.5 5.5 0 0 1 0 11H11" }
        }
    }
}

#[component]
pub fn KeyIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            circle { cx: "8", cy: "15", r: "4" }
            path { d: "m10.8 12.2 9-9M17 6l3 3M14 9l2 2" }
        }
    }
}

#[component]
pub fn QrCodeIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            rect { width: "5", height: "5", x: "3", y: "3", rx: "1" }
            rect { width: "5", height: "5", x: "16", y: "3", rx: "1" }
            rect { width: "5", height: "5", x: "3", y: "16", rx: "1" }
            path { d: "M21 16h-3a2 2 0 0 0-2 2v3" }
            path { d: "M21 21v.01" }
            path { d: "M12 7v3a2 2 0 0 1-2 2H7" }
            path { d: "M3 12h.01" }
            path { d: "M12 3h.01" }
            path { d: "M12 16v.01" }
            path { d: "M16 12h1" }
            path { d: "M21 12v.01" }
            path { d: "M12 21v-1" }
        }
    }
}

#[component]
pub fn UserMinusIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            circle { cx: "9", cy: "8", r: "4" }
            path { d: "M2 21a7 7 0 0 1 14 0" }
            path { d: "M17 11h5" }
        }
    }
}

#[component]
pub fn ShieldIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M12 3 4 6v6c0 5 3.4 8.4 8 9 4.6-.6 8-4 8-9V6z" }
        }
    }
}

#[component]
pub fn SunIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            circle { cx: "12", cy: "12", r: "4" }
            path { d: "M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" }
        }
    }
}

#[component]
pub fn MoonIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5z" }
        }
    }
}

#[component]
pub fn DeviceIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            rect { x: "6", y: "2", width: "12", height: "20", rx: "3" }
            path { d: "M12 6h3v12h-3z", fill: "currentColor", stroke: "none" }
        }
    }
}

#[component]
pub fn EyeOffIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.747 10.747 0 0 1-1.444 2.49" }
            path { d: "M14.084 14.158a3 3 0 0 1-4.242-4.242" }
            path { d: "M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143" }
            path { d: "m2 2 20 20" }
        }
    }
}


#[component]
pub fn HelpIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            circle { cx: "12", cy: "12", r: "10" }
            path { d: "M9.09 9a3 3 0 0 1 5.83 1c0 2-3 3-3 3" }
            path { d: "M12 17h.01" }
        }
    }
}

#[component]
pub fn EyeIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0" }
            circle { cx: "12", cy: "12", r: "3" }
        }
    }
}

#[component]
pub fn FileTextIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z" }
            path { d: "M14 2v4a2 2 0 0 0 2 2h4" }
            path { d: "M16 13H8" }
            path { d: "M16 17H8" }
        }
    }
}

#[component]
pub fn ScaleIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "m16 16 3-8 3 8c-.87.65-1.92 1-3 1s-2.13-.35-3-1Z" }
            path { d: "m2 16 3-8 3 8c-.87.65-1.92 1-3 1s-2.13-.35-3-1Z" }
            path { d: "M7 21h10" }
            path { d: "M12 3v18" }
            path { d: "M3 7h2c2 0 5-1 7-2 2 1 5 2 7 2h2" }
        }
    }
}

#[component]
pub fn BankIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            "aria-hidden": "true",
            width: rem(size),
            height: rem(size),
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M10 18v-7" }
            path { d: "M11.12 2.198a2 2 0 0 1 1.76.006l7.866 3.847c.476.233.31.949-.22.949H3.474c-.53 0-.695-.716-.22-.949z" }
            path { d: "M14 18v-7" }
            path { d: "M18 18v-7" }
            path { d: "M3 22h18" }
            path { d: "M6 18v-7" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_size_in_px_is_drawn_in_rem() {
        assert_eq!(rem(ICON_ACTION), "1.25rem");
        assert_eq!(rem(ICON_HEADER), "1.375rem");
        assert_eq!(rem(ICON_INLINE), "1rem");
    }
}

#[component]
pub fn PlaneIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg { xmlns: "http://www.w3.org/2000/svg", "aria-hidden": "true", width: rem(size), height: rem(size), view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.75", stroke_linecap: "round", stroke_linejoin: "round",
            path { d: "M17.8 19.2 16 11l3.5-3.5C21 6 21.5 4 21 3c-1-.5-3 0-4.5 1.5L13 8 4.8 6.2c-.5-.1-.9.1-1.1.5l-.3.5c-.2.5-.1 1 .3 1.3L9 12l-2 3H4l-1 1 3 2 2 3 1-1v-3l3-2 3.5 5.3c.3.4.8.5 1.3.3l.5-.2c.4-.3.6-.7.5-1.2z" }
        }
    }
}

#[component]
pub fn CloudOffIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg { xmlns: "http://www.w3.org/2000/svg", "aria-hidden": "true", width: rem(size), height: rem(size), view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.75", stroke_linecap: "round", stroke_linejoin: "round",
            path { d: "m2 2 20 20" }
            path { d: "M5.782 5.782A7 7 0 0 0 9 19h8.5a4.5 4.5 0 0 0 1.307-.193" }
            path { d: "M21.532 16.5A4.5 4.5 0 0 0 17.5 10h-1.79A7.008 7.008 0 0 0 10 5.07" }
        }
    }
}

#[component]
pub fn TagIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg { xmlns: "http://www.w3.org/2000/svg", "aria-hidden": "true", width: rem(size), height: rem(size), view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.75", stroke_linecap: "round", stroke_linejoin: "round",
            path { d: "M12.586 2.586A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l6.58-6.58a2.426 2.426 0 0 0 0-3.42z" }
            circle { cx: "7.5", cy: "7.5", r: ".5", fill: "currentColor" }
        }
    }
}

#[component]
pub fn PieChartIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg { xmlns: "http://www.w3.org/2000/svg", "aria-hidden": "true", width: rem(size), height: rem(size), view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.75", stroke_linecap: "round", stroke_linejoin: "round",
            path { d: "M21 12c.552 0 1.005-.449.95-.998a10 10 0 0 0-8.953-8.951c-.55-.055-.998.398-.998.95v8a1 1 0 0 0 1 1z" }
            path { d: "M21.21 15.89A10 10 0 1 1 8 2.83" }
        }
    }
}

#[component]
pub fn TargetIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg { xmlns: "http://www.w3.org/2000/svg", "aria-hidden": "true", width: rem(size), height: rem(size), view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.75", stroke_linecap: "round", stroke_linejoin: "round",
            circle { cx: "12", cy: "12", r: "10" }
            circle { cx: "12", cy: "12", r: "6" }
            circle { cx: "12", cy: "12", r: "2" }
        }
    }
}

#[component]
pub fn AwardIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg { xmlns: "http://www.w3.org/2000/svg", "aria-hidden": "true", width: rem(size), height: rem(size), view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.75", stroke_linecap: "round", stroke_linejoin: "round",
            path { d: "m15.477 12.89 1.515 8.526a.5.5 0 0 1-.81.47l-3.58-2.687a1 1 0 0 0-1.197 0l-3.586 2.686a.5.5 0 0 1-.81-.469l1.514-8.526" }
            circle { cx: "12", cy: "8", r: "6" }
        }
    }
}

#[component]
pub fn CopyIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg { xmlns: "http://www.w3.org/2000/svg", "aria-hidden": "true", width: rem(size), height: rem(size), view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.75", stroke_linecap: "round", stroke_linejoin: "round",
            rect { x: "9", y: "9", width: "13", height: "13", rx: "2" }
            path { d: "M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" }
        }
    }
}

#[component]
pub fn DuplicateIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg { xmlns: "http://www.w3.org/2000/svg", "aria-hidden": "true", width: rem(size), height: rem(size), view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.75", stroke_linecap: "round", stroke_linejoin: "round",
            rect { x: "8", y: "8", width: "14", height: "14", rx: "2" }
            path { d: "M4 16a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2" }
            path { d: "M15 12v6M12 15h6" }
        }
    }
}

#[component]
pub fn RefreshIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg { xmlns: "http://www.w3.org/2000/svg", "aria-hidden": "true", width: rem(size), height: rem(size), view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.75", stroke_linecap: "round", stroke_linejoin: "round",
            path { d: "M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8" }
            path { d: "M21 3v5h-5" }
            path { d: "M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16" }
            path { d: "M8 16H3v5" }
        }
    }
}

#[component]
pub fn GiftIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg { xmlns: "http://www.w3.org/2000/svg", "aria-hidden": "true", width: rem(size), height: rem(size), view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.75", stroke_linecap: "round", stroke_linejoin: "round",
            rect { x: "3", y: "8", width: "18", height: "4", rx: "1" }
            path { d: "M5 12v8h14v-8M12 8v12M12 8c-2-4-6-4-6-1.5S9.5 8 12 8c2.5 0 6 1 6-1.5S14 4 12 8" }
        }
    }
}

#[component]
pub fn InfoIcon(#[props(default = ICON_ACTION)] size: u32) -> Element {
    rsx! {
        svg { xmlns: "http://www.w3.org/2000/svg", "aria-hidden": "true", width: rem(size), height: rem(size), view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.75", stroke_linecap: "round", stroke_linejoin: "round",
            circle { cx: "12", cy: "12", r: "9" }
            path { d: "M12 8h.01M11 12h1v4h1" }
        }
    }
}
