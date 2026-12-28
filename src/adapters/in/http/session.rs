use crate::adapters::r#in::http::auth::Permissions;

// Browser sessions, for the browsable API: the store, its tokens and cookie,
// CSRF, and the layer that turns a browser form into an API request come from
// auth-rs, shared with unified-api. What is ours is the cookie's name
// and the permissions a session holds.
//
// Why a session at all, when the API already has keys: Swagger's Authorize
// button works because Swagger never navigates — it holds the key in
// JavaScript and attaches it to the `fetch` calls it makes itself. A browsable
// API is the opposite. Every click is a document navigation, and a document
// navigation carries no custom headers. That is the whole reason AWX has a
// login form and a session cookie rather than a header box.
pub const COOKIE_NAME: &str = "ugitops_session";

pub use auth_rs::http::{FormControls, Issued, SessionKind, cookie_value, csrf_matches, new_token};

pub type SessionStore = auth_rs::http::SessionStore<Permissions>;
pub type Sessions = auth_rs::http::Sessions<Permissions>;
pub type Authenticated = auth_rs::http::Authenticated<Permissions>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cookie_is_found_among_others() {
        let header = "theme=dark; ugitops_session=deadbeef; other=1";
        assert_eq!(cookie_value(header, COOKIE_NAME), Some("deadbeef"));
        assert_eq!(cookie_value("theme=dark", COOKIE_NAME), None);
        // A cookie whose name merely ends with ours must not match
        assert_eq!(cookie_value("not_ugitops_session=x", COOKIE_NAME), None);
    }
}
