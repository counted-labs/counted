pub mod draw;
pub mod link;
pub mod page;
pub mod state;

pub use page::{SantaDe, SantaEn, SantaEs, SantaFr, SantaIt, SantaNl};

/// One URL per language, so each is indexed in its own language (docs/plans/secret-santa.md).
/// Must equal the routes in `route.rs`; a test checks it.
pub const PAGES: [(&str, &str); 6] = [
    ("fr", "/tirage-au-sort-secret-santa"),
    ("en", "/secret-santa-generator"),
    ("de", "/wichteln-online"),
    ("nl", "/lootjes-trekken"),
    ("es", "/amigo-invisible"),
    ("it", "/babbo-natale-segreto"),
];

pub fn path_of(lang: &str) -> &'static str {
    PAGES.iter().find(|(code, _)| *code == lang).map(|(_, path)| *path).unwrap_or(PAGES[1].1)
}

/// The language a request path fixes, ahead of the cookie and `Accept-Language`.
pub fn lang_of_path(path: &str) -> Option<&'static str> {
    let path = path.split(['?', '#']).next().unwrap_or("").trim_end_matches('/');
    PAGES.iter().find(|(_, p)| *p == path).map(|(code, _)| *code)
}

/// The page being served or booted is one of these: the web entry skips its splash there, so the
/// server-rendered page shows at once. The request path on the server, the location in the
/// browser, so both renders agree.
pub fn on_santa_page() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window().and_then(|w| w.location().pathname().ok()).is_some_and(|p| lang_of_path(&p).is_some())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        dioxus::fullstack::FullstackContext::current().is_some_and(|ctx| lang_of_path(ctx.parts_mut().uri.path()).is_some())
    }
}

pub fn site_home(lang: &str) -> &'static str {
    match lang {
        "fr" => "/",
        "de" => "/de/",
        "nl" => "/nl/",
        "es" => "/es/",
        "it" => "/it/",
        _ => "/en/",
    }
}

pub fn site_features(lang: &str) -> &'static str {
    match lang {
        "fr" => "/fonctionnalites",
        "de" => "/de/funktionen",
        "nl" => "/nl/functies",
        "es" => "/es/funciones",
        "it" => "/it/funzionalita",
        _ => "/en/features",
    }
}

pub fn site_guides(lang: &str) -> &'static str {
    match lang {
        "fr" => "/guide/",
        "de" => "/de/guide/",
        "nl" => "/nl/guide/",
        "es" => "/es/guide/",
        "it" => "/it/guide/",
        _ => "/en/guide/",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::route::Route;
    use std::str::FromStr;

    #[test]
    fn every_page_is_its_route_and_fixes_its_language() {
        let routes = [Route::SantaFr {}, Route::SantaEn {}, Route::SantaDe {}, Route::SantaNl {}, Route::SantaEs {}, Route::SantaIt {}];
        for ((code, path), route) in PAGES.iter().zip(routes) {
            assert_eq!(route.to_string(), *path);
            assert_eq!(Route::from_str(path).unwrap(), route);
            assert_eq!(lang_of_path(path), Some(*code));
            assert_eq!(lang_of_path(&format!("{path}/")), Some(*code));
            assert_eq!(lang_of_path(&format!("{path}?x=1")), Some(*code));
            assert_eq!(path_of(code), *path);
        }
        assert_eq!(lang_of_path("/projects"), None);
        assert_eq!(lang_of_path("/"), None);
    }
}
