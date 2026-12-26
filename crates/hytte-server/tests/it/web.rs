use std::fs;

use reqwest::StatusCode;
use reqwest::header::{CACHE_CONTROL, CONTENT_ENCODING};
use tempfile::TempDir;

use crate::server::{Server, command_with_admin};

const INDEX: &str = "<title>Hytte</title>";
const SCRIPT: &str = "console.log('snow falls on the cabin roof')";

struct Site {
    server: Server,
    _dir: TempDir,
}

fn site() -> Site {
    let dir = tempfile::tempdir().unwrap();
    let web = dir.path().join("web");
    fs::create_dir_all(web.join("assets")).unwrap();
    fs::write(web.join("index.html"), INDEX).unwrap();
    fs::write(web.join("assets/index-1a2b.js"), SCRIPT).unwrap();
    let server = Server::start(command_with_admin(dir.path()).env("HYTTE_WEB_DIR", web));
    Site { server, _dir: dir }
}

#[test]
fn every_page_loads_the_app_and_checks_for_updates() {
    let site = site();
    for path in ["/", "/login", "/invite/abc"] {
        let page = site.server.page(path).send().unwrap();
        assert_eq!(page.status(), StatusCode::OK);
        assert_eq!(page.headers()[CACHE_CONTROL], "no-cache");
        assert!(page.headers().contains_key("content-security-policy"));
        assert_eq!(page.text().unwrap(), INDEX);
    }
}

#[test]
fn assets_are_compressed_and_cached_forever() {
    let site = site();
    let asset = site
        .server
        .page("/assets/index-1a2b.js")
        .header("accept-encoding", "br")
        .send()
        .unwrap();
    assert_eq!(asset.status(), StatusCode::OK);
    assert_eq!(asset.headers()[CONTENT_ENCODING], "br");
    assert_eq!(
        asset.headers()[CACHE_CONTROL],
        "public, max-age=31536000, immutable"
    );
}

#[test]
fn unknown_assets_and_api_paths_are_not_found() {
    let site = site();
    for path in ["/assets/gone.js", "/api/v1/nothing"] {
        let answer = site.server.page(path).send().unwrap();
        assert_eq!(answer.status(), StatusCode::NOT_FOUND);
    }
}
