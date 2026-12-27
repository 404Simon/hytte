use reqwest::{Method, StatusCode};

use crate::server::{EMAIL, PASSWORD, Server, command_with_admin};

#[test]
fn other_sites_cannot_change_anything() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(&mut command_with_admin(dir.path()));
    let token = server.token(EMAIL, PASSWORD);
    let logout = |site: &str| {
        server
            .request(Method::POST, "/auth/logout")
            .bearer_auth(&token)
            .header("Sec-Fetch-Site", site)
            .send()
            .unwrap()
            .status()
    };

    for site in ["same-site", "cross-site"] {
        assert_eq!(logout(site), StatusCode::FORBIDDEN, "{site}");
    }
    let read = server
        .request(Method::GET, "/auth/me")
        .bearer_auth(&token)
        .header("Sec-Fetch-Site", "cross-site")
        .send()
        .unwrap();
    assert_eq!(read.status(), StatusCode::OK);
    assert_eq!(logout("same-origin"), StatusCode::NO_CONTENT);
}
