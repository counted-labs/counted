use dioxus::prelude::*;
use crate::tid;

use crate::common::LocalStorageState;
use crate::friends::FriendsStore;
use crate::icons::{HomeIcon, UsersIcon, WalletIcon, ICON_ACTION};
use crate::projects::openable;
use crate::route::{project_id_of, Route};
use shared::Account;
use uuid::Uuid;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DockTab {
    Projects,
    Personal,
    Friends,
}

/// The tab a page sits under. Exhaustive, like `route_depth`: a new route has to say where it lives.
fn active_tab(route: &Route, personal: Option<Uuid>) -> Option<DockTab> {
    if personal.is_some() && project_id_of(route) == personal {
        return Some(DockTab::Personal);
    }
    match route {
        Route::MePage {} => Some(DockTab::Personal),
        Route::FriendsPage {} => Some(DockTab::Friends),
        Route::ProjectsPage {}
        | Route::ExpensesPage { .. }
        | Route::PaymentPage { .. }
        | Route::ProjectHistoryPage { .. }
        | Route::RecurringPage { .. }
        | Route::RecurringRulePage { .. }
        | Route::GroupChartsPage { .. }
        | Route::ChartsPage {}
        | Route::SettingsPage {}
        | Route::LoginPage {}
        | Route::RegisterPage {}
        | Route::ForgotPasswordPage {}
        | Route::ResetPage { .. }
        | Route::PaymentMethodsPage {}
        | Route::BadgesPage {}
        | Route::HelpPage {}
        | Route::PrivacyPage {}
        | Route::TermsPage {}
        | Route::LegalNoticePage {}
        | Route::LicensesPage {} => Some(DockTab::Projects),
        Route::VerifyEmailPage { .. }
        | Route::UnsubscribePage { .. }
        | Route::DemoPage { .. }
        | Route::SantaFr {}
        | Route::SantaEn {}
        | Route::SantaDe {}
        | Route::SantaNl {}
        | Route::SantaEs {}
        | Route::SantaIt {}
        | Route::NotFoundPage { .. } => None,
    }
}

fn is_tab_root(route: &Route, personal: Option<Uuid>) -> bool {
    match route {
        Route::ProjectsPage {} | Route::MePage {} | Route::FriendsPage {} => true,
        Route::ExpensesPage { project_id } => personal == Some(*project_id),
        _ => false,
    }
}

/// The dock stays on pushed pages, as UIKit's tab bar and M3's navigation bar do. Only the two
/// pages that are a step in a flow rather than a place go without: the e-mail check and the demo
/// loader, both gone once they answer.
fn shows_dock(route: &Route) -> bool {
    !matches!(
        route,
        Route::VerifyEmailPage { .. }
            | Route::UnsubscribePage { .. }
            | Route::DemoPage { .. }
            | Route::SantaFr {}
            | Route::SantaEn {}
            | Route::SantaDe {}
            | Route::SantaNl {}
            | Route::SantaEs {}
            | Route::SantaIt {}
    )
}

/// Each tab keeps its own place, as on iOS and Android: leaving a project for another tab and
/// tapping Projects again reopens that project, while tapping Projects from inside it goes up to
/// the list. Returns where to go (`None` for a re-tap) and the project the Projects tab remembers.
fn dock_nav(route: &Route, tapped: DockTab, remembered: Option<Uuid>, personal: Option<Uuid>) -> (Option<Route>, Option<Uuid>) {
    let from = active_tab(route, personal);
    let memory = match (from, tapped) {
        (Some(DockTab::Projects), DockTab::Projects) => None,
        (Some(DockTab::Projects), _) => project_id_of(route),
        _ => remembered,
    };
    let target = match tapped {
        DockTab::Projects if from != Some(DockTab::Projects) => remembered
            .map(|project_id| Route::ExpensesPage { project_id })
            .unwrap_or(Route::ProjectsPage {}),
        DockTab::Projects => Route::ProjectsPage {},
        DockTab::Personal => personal.map(|project_id| Route::ExpensesPage { project_id }).unwrap_or(Route::MePage {}),
        DockTab::Friends => Route::FriendsPage {},
    };
    if *route == target {
        return (None, memory);
    }
    (Some(target), memory)
}

/// `/me` stands in for the personal project: leaving it for the project is no step down.
fn dock_hop(route: &Route, tapped: DockTab, personal: Option<Uuid>) -> crate::common::page_transition::DockHop {
    use crate::common::page_transition::DockHop;
    if active_tab(route, personal) == Some(tapped) && !matches!(route, Route::MePage {}) { DockHop::TabRoot } else { DockHop::OtherTab }
}

/// The two pages only Projets pushes: on a phone, leaving one goes back to it, since a replace
/// would hold Projets twice and one back press would do nothing.
fn pushed_from_projects(route: &Route) -> bool {
    matches!(route, Route::SettingsPage {} | Route::ChartsPage {})
}

#[derive(Clone, Copy)]
struct SwitchTab(Callback<DockTab>);

/// The personal project the Perso tab opens, `None` until the first render has matched the server's.
#[derive(Clone, Copy)]
struct PersonalTab(Memo<Option<Uuid>>);

/// Called by `AppLayout`, which never remounts, so the remembered project survives every tab switch.
pub fn use_tab_switch_provider() {
    let nav = use_navigator();
    let ls = use_context::<Signal<LocalStorageState>>();
    let auth = use_context::<Signal<Option<Account>>>();
    let mut last_project = use_signal(|| None::<Uuid>);
    // The route is read at tap time. A remembered project left or forgotten since falls back to the
    // list.
    let switch = use_callback(move |tab: DockTab| {
        let personal = openable(&ls.peek(), auth.peek().as_ref());
        let remembered = last_project
            .peek()
            .filter(|id| Some(*id) != personal && ls.peek().projects.iter().any(|p| p.project_id == *id));
        let current = router().current::<Route>();
        let (target, memory) = dock_nav(&current, tab, remembered, personal);
        last_project.set(memory);
        // No haptic: UITabBar and Material's navigation bar are silent (D4 in docs/plans/native-feel.md).
        let Some(target) = target else { return };
        crate::common::page_transition::mark_dock_hop(dock_hop(&current, tab, personal));
        let native = cfg!(any(target_os = "android", target_os = "ios"));
        if native && tab == DockTab::Projects && pushed_from_projects(&current) && nav.can_go_back() {
            nav.go_back();
        } else {
            let _ = nav.replace(target);
        }
    });
    use_context_provider(|| SwitchTab(switch));

    let mut mounted = use_signal(|| false);
    use_effect(move || mounted.set(true));
    let personal = use_memo(move || if mounted() { openable(&ls.read(), auth.read().as_ref()) } else { None });
    use_context_provider(|| PersonalTab(personal));
}

/// The only way to another tab: a push would stack the tabs under one another.
pub fn use_switch_tab() -> Callback<DockTab> {
    use_context::<SwitchTab>().0
}

pub fn use_personal_tab() -> Memo<Option<Uuid>> {
    use_context::<PersonalTab>().0
}

/// Opens a project from a link: the personal one is a tab, any other a page over what is shown.
pub fn use_open_project() -> Callback<Uuid> {
    let nav = use_navigator();
    let switch = use_switch_tab();
    let ls = use_context::<Signal<LocalStorageState>>();
    use_callback(move |project_id: Uuid| {
        if ls.peek().personal_project == Some(project_id) {
            switch.call(DockTab::Personal);
        } else {
            let _ = nav.push(Route::ExpensesPage { project_id });
        }
    })
}

/// A count over an icon: a true circle at one digit, a pill beyond.
pub const COUNT_BUBBLE: &str = "absolute min-w-4 h-4 px-1 rounded-full text-center text-[0.625rem] leading-4 font-bold tabular-nums";

fn friends_label(requests: usize, codes: usize) -> String {
    let mut parts = vec![tid!("friends-title")];
    if requests > 0 {
        parts.push(tid!("nav-friends-requests", count: requests as i64));
    }
    if codes > 0 {
        parts.push(tid!("nav-friends-codes", count: codes as i64));
    }
    parts.join(", ")
}

#[component]
pub fn BottomDock() -> Element {
    let route = use_route::<Route>();
    let go = use_switch_tab();
    let personal = use_personal_tab()();
    let friends = use_context::<FriendsStore>();
    let auth = use_context::<Signal<Option<Account>>>();

    if !shows_dock(&route) {
        return rsx! {};
    }

    // A column, not a centred icon: HIG tab bars label every tab, and an icon-only bar is the
    // single loudest "this is a web app" tell in the whole shell.
    //
    // Concentric: the tab pill's radius (h-12 / 2 = 24px) plus the dock's p-1.5 and 1px border
    // equals the dock's own radius (31px), so both arcs share a centre. The dock stays 62px tall,
    // which is what lets `.safe-bottom-fab` and every page's `pb-24`/`pb-36` stay as they are.
    //
    // The active item is a gradient, so a `hover:bg-*` would be painted over by its
    // `background-image` - brightness is the one thing the gradient can't occlude. `transition`
    // rather than `transition-colors` so the filter animates too. Tailwind wraps `hover:` in
    // `@media (hover: hover)`, so touch devices are unaffected.
    let btn_class = |active: bool| -> &'static str {
        if active {
            "w-full h-12 flex flex-col items-center justify-center gap-0.5 rounded-full bg-gradient-brand text-primary-content hover:brightness-110 active:brightness-95 transition"
        } else {
            "w-full h-12 flex flex-col items-center justify-center gap-0.5 rounded-full hover:text-secondary-content active:bg-base-200 active:text-secondary-content transition-colors"
        }
    };
    let label_class = "dock-label leading-none font-medium max-w-full overflow-x-clip text-ellipsis whitespace-nowrap";

    let lit = active_tab(&route, personal);
    let root = is_tab_root(&route, personal);
    // "true", not "page", below a tab: the tab is the current section, not the current page.
    let aria_current = move |tab: DockTab| (lit == Some(tab)).then_some(if root { "page" } else { "true" });
    let (requests, codes) = auth.read().as_ref().map(|a| friends.waiting(a.id)).unwrap_or_default();

    rsx! {
        nav {
            class: "fixed safe-bottom-dock left-0 right-0 z-50 flex justify-center px-8 pointer-events-none",
            aria_label: tid!("nav-main"),
            // `chrome-material` replaces the solid fill: bars over content are translucent on iOS and
            // the web. It is in native-feel.css, which desktop does not link, so desktop keeps
            // `bg-base-100` from the class below it - material simply wins where it exists.
            div { class: "bg-base-100 chrome-material rounded-full p-1.5 grid grid-cols-3 items-center w-full max-w-xs shadow-soft border border-base-200 pointer-events-auto",
                button {
                    id: "nav-projects",
                    r#type: "button",
                    class: btn_class(lit == Some(DockTab::Projects)),
                    aria_label: tid!("nav-projects"),
                    aria_current: aria_current(DockTab::Projects),
                    onclick: move |_| go.call(DockTab::Projects),
                    HomeIcon { size: ICON_ACTION }
                    span { class: label_class, {tid!("nav-projects")} }
                }
                button {
                    id: "nav-personal",
                    r#type: "button",
                    class: btn_class(lit == Some(DockTab::Personal)),
                    aria_label: tid!("nav-personal"),
                    aria_current: aria_current(DockTab::Personal),
                    onclick: move |_| go.call(DockTab::Personal),
                    WalletIcon { size: ICON_ACTION }
                    span { class: label_class, {tid!("nav-personal")} }
                }
                button {
                    id: "nav-friends",
                    r#type: "button",
                    class: "relative {btn_class(lit == Some(DockTab::Friends))}",
                    aria_label: friends_label(requests, codes),
                    aria_current: aria_current(DockTab::Friends),
                    onclick: move |_| go.call(DockTab::Friends),
                    if requests + codes > 0 {
                        span { id: "nav-friends-count", class: "{COUNT_BUBBLE} top-[0.1875rem] left-[calc(50%+0.3125rem)]", class: if lit == Some(DockTab::Friends) { "bg-base-100 text-primary" } else { "bg-primary text-primary-content" }, "{requests + codes}" }
                    }
                    UsersIcon { size: ICON_ACTION }
                    span { class: label_class, {tid!("friends-title")} }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::page_transition::{nav_direction, shell_nav, NavDirection};

    const MINE: Uuid = Uuid::from_u128(1);
    const TRIP: Uuid = Uuid::from_u128(2);

    fn project(id: Uuid) -> Route {
        Route::ExpensesPage { project_id: id }
    }

    fn inside(project_id: Uuid) -> [Route; 6] {
        [
            Route::ExpensesPage { project_id },
            Route::PaymentPage { project_id, expense_id: 1 },
            Route::ProjectHistoryPage { project_id },
            Route::RecurringPage { project_id },
            Route::RecurringRulePage { project_id, rule_id: Uuid::nil() },
            Route::GroupChartsPage { project_id },
        ]
    }

    fn under_projects() -> [Route; 12] {
        [
            Route::ChartsPage {},
            Route::SettingsPage {},
            Route::PaymentMethodsPage {},
            Route::BadgesPage {},
            Route::HelpPage {},
            Route::PrivacyPage {},
            Route::TermsPage {},
            Route::LegalNoticePage {},
            Route::LicensesPage {},
            Route::LoginPage {},
            Route::RegisterPage {},
            Route::ForgotPasswordPage {},
        ]
    }

    #[test]
    fn the_personal_project_lights_its_own_tab_and_a_group_never_does() {
        for route in inside(MINE) {
            assert_eq!(active_tab(&route, Some(MINE)), Some(DockTab::Personal), "{route:?}");
            assert_eq!(active_tab(&route, None), Some(DockTab::Projects), "before the page has mounted: {route:?}");
            assert!(shows_dock(&route), "{route:?}");
        }
        for route in inside(TRIP) {
            assert_eq!(active_tab(&route, Some(MINE)), Some(DockTab::Projects), "{route:?}");
        }
        assert_eq!(active_tab(&Route::MePage {}, None), Some(DockTab::Personal));
        assert_eq!(active_tab(&Route::FriendsPage {}, None), Some(DockTab::Friends));
    }

    #[test]
    fn settings_statistics_and_sign_in_sit_under_projects() {
        for route in under_projects() {
            assert_eq!(active_tab(&route, Some(MINE)), Some(DockTab::Projects), "{route:?}");
            assert!(shows_dock(&route), "{route:?}");
            assert!(!is_tab_root(&route, Some(MINE)), "{route:?}");
            assert_eq!(dock_nav(&route, DockTab::Projects, None, Some(MINE)), (Some(Route::ProjectsPage {}), None), "{route:?}");
            assert_eq!(dock_nav(&route, DockTab::Friends, Some(TRIP), Some(MINE)), (Some(Route::FriendsPage {}), None), "{route:?}");
        }
    }

    #[test]
    fn the_tab_roots() {
        for route in [Route::ProjectsPage {}, Route::MePage {}, Route::FriendsPage {}, project(MINE)] {
            assert!(is_tab_root(&route, Some(MINE)), "{route:?}");
        }
        assert!(!is_tab_root(&project(TRIP), Some(MINE)));
        assert!(!is_tab_root(&project(MINE), None));
        assert!(!is_tab_root(&Route::GroupChartsPage { project_id: MINE }, Some(MINE)));
    }

    #[test]
    fn retapping_a_tab_root_is_a_no_op() {
        assert_eq!(dock_nav(&Route::ProjectsPage {}, DockTab::Projects, None, Some(MINE)), (None, None));
        assert_eq!(dock_nav(&project(MINE), DockTab::Personal, Some(TRIP), Some(MINE)), (None, Some(TRIP)));
        assert_eq!(dock_nav(&Route::MePage {}, DockTab::Personal, Some(TRIP), None), (None, Some(TRIP)));
        assert_eq!(dock_nav(&Route::FriendsPage {}, DockTab::Friends, Some(TRIP), Some(MINE)), (None, Some(TRIP)));
    }

    #[test]
    fn projects_remembers_the_group_left_for_another_tab_and_never_the_personal_project() {
        for route in inside(TRIP) {
            assert_eq!(dock_nav(&route, DockTab::Personal, None, Some(MINE)), (Some(project(MINE)), Some(TRIP)), "{route:?}");
            assert_eq!(dock_nav(&route, DockTab::Friends, None, Some(MINE)), (Some(Route::FriendsPage {}), Some(TRIP)), "{route:?}");
            assert_eq!(dock_nav(&route, DockTab::Projects, Some(TRIP), Some(MINE)), (Some(Route::ProjectsPage {}), None), "{route:?}");
        }
        for route in inside(MINE) {
            assert_eq!(dock_nav(&route, DockTab::Projects, Some(TRIP), Some(MINE)), (Some(project(TRIP)), Some(TRIP)), "{route:?}");
            assert_eq!(dock_nav(&route, DockTab::Projects, None, Some(MINE)), (Some(Route::ProjectsPage {}), None), "{route:?}");
            assert_eq!(dock_nav(&route, DockTab::Friends, None, Some(MINE)), (Some(Route::FriendsPage {}), None), "{route:?}");
        }
    }

    #[test]
    fn leaving_the_list_for_another_tab_forgets_any_group() {
        assert_eq!(dock_nav(&Route::ProjectsPage {}, DockTab::Friends, Some(TRIP), Some(MINE)), (Some(Route::FriendsPage {}), None));
    }

    #[test]
    fn perso_opens_its_door_when_the_project_cannot_be_opened() {
        assert_eq!(dock_nav(&Route::ProjectsPage {}, DockTab::Personal, None, None), (Some(Route::MePage {}), None));
        assert_eq!(dock_nav(&Route::MePage {}, DockTab::Personal, None, Some(MINE)), (Some(project(MINE)), None));
    }

    /// Depth alone reads Amis to the remembered project as a push, which parked Amis as the iOS
    /// swipe preview of that project.
    #[test]
    fn another_tab_is_never_a_push() {
        let tabs = [
            (Route::FriendsPage {}, DockTab::Projects),
            (Route::ProjectsPage {}, DockTab::Personal),
            (project(MINE), DockTab::Projects),
            (Route::MePage {}, DockTab::Personal),
        ];
        for (from, tapped) in tabs {
            let target = dock_nav(&from, tapped, Some(TRIP), Some(MINE)).0.expect("goes somewhere");
            assert_eq!(shell_nav(&from, &target, Some(dock_hop(&from, tapped, Some(MINE)))), (NavDirection::Lateral, false), "{from:?}");
        }
        assert_eq!(nav_direction(&Route::FriendsPage {}, &project(TRIP)), NavDirection::Forward);
    }

    #[test]
    fn its_own_tab_from_a_page_below_goes_back_and_drops_every_parked_page() {
        let below = [
            (Route::PaymentPage { project_id: TRIP, expense_id: 7 }, DockTab::Projects),
            (Route::LicensesPage {}, DockTab::Projects),
            (Route::PaymentPage { project_id: MINE, expense_id: 7 }, DockTab::Personal),
            (Route::GroupChartsPage { project_id: MINE }, DockTab::Personal),
        ];
        for (from, tapped) in below {
            let target = dock_nav(&from, tapped, None, Some(MINE)).0.expect("goes to the root");
            assert!(is_tab_root(&target, Some(MINE)));
            assert_eq!(shell_nav(&from, &target, Some(dock_hop(&from, tapped, Some(MINE)))), (NavDirection::Back, true), "{from:?}");
        }
    }

    #[test]
    fn the_flow_steps_have_no_dock() {
        assert!(!shows_dock(&Route::VerifyEmailPage { token: String::new() }));
        assert!(!shows_dock(&Route::DemoPage { lang: String::new() }));
        assert!(!shows_dock(&Route::SantaFr {}));
    }
}
