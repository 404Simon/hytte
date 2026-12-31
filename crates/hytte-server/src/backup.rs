use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::Context;
use jiff::{SignedDuration, Timestamp};
use sqlx::SqlitePool;
use tokio::fs::{self, File};

use crate::{db, monitoring, push, secrets};

const DIR: &str = "backup";
const DAY: i64 = 24 * 60 * 60;
const ONE_O_CLOCK: i64 = 60 * 60;

pub async fn run_nightly(db: SqlitePool, data_dir: PathBuf) {
    loop {
        tokio::time::sleep(until_night(Timestamp::now()).unsigned_abs()).await;
        monitoring::task("backup", back_up(&db, &data_dir)).await;
    }
}

fn until_night(now: Timestamp) -> SignedDuration {
    let since_last = (now.as_second() - ONE_O_CLOCK).rem_euclid(DAY);
    SignedDuration::from_secs(DAY - since_last)
}

pub fn file(data_dir: &Path) -> PathBuf {
    data_dir.join(DIR).join(db::FILE)
}

async fn back_up(db: &SqlitePool, data_dir: &Path) -> anyhow::Result<()> {
    let dir = data_dir.join(DIR);
    fs::create_dir_all(&dir).await?;
    for key in [secrets::KEY_FILE, push::KEY_FILE] {
        fs::copy(data_dir.join(key), dir.join(key))
            .await
            .with_context(|| format!("copy {key}"))?;
    }
    let unfinished = dir.join("unfinished.db");
    match fs::remove_file(&unfinished).await {
        Err(error) if error.kind() != ErrorKind::NotFound => return Err(error.into()),
        _ => {}
    }
    sqlx::query("VACUUM INTO ?")
        .bind(unfinished.to_str().context("the path is not UTF-8")?)
        .execute(db)
        .await?;
    File::open(&unfinished).await?.sync_all().await?;
    fs::rename(&unfinished, file(data_dir)).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::push::Push;
    use crate::secrets::Secrets;
    use crate::web_client::WebClient;

    #[tokio::test]
    async fn a_server_can_start_from_the_latest_backup() {
        let dir = tempfile::tempdir().unwrap();
        let db = db::open(dir.path()).await.unwrap();
        let sealed = Secrets::open(dir.path()).unwrap().seal("token").unwrap();
        let web_client = WebClient::new(crate::networks::Networks::default()).unwrap();
        Push::new(web_client, dir.path()).unwrap();
        back_up(&db, dir.path()).await.unwrap();
        sqlx::raw_sql("INSERT INTO projects (id, name) VALUES (x'01', 'Band')")
            .execute(&db)
            .await
            .unwrap();
        let backup = dir.path().join("backup");
        std::fs::write(backup.join("unfinished.db"), "interrupted").unwrap();

        back_up(&db, dir.path()).await.unwrap();

        let restored = db::open(&backup).await.unwrap();
        let names: Vec<String> = sqlx::query_scalar("SELECT name FROM projects")
            .fetch_all(&restored)
            .await
            .unwrap();
        assert_eq!(names, ["Band"]);
        let secrets = Secrets::open(&backup).unwrap();
        assert_eq!(secrets.unseal(&sealed).unwrap(), "token");
        let push_key = |dir: &Path| std::fs::read(dir.join(push::KEY_FILE)).unwrap();
        assert_eq!(push_key(&backup), push_key(dir.path()));
    }

    #[test]
    fn the_next_backup_is_at_one_o_clock() {
        for (now, hours) in [
            ("2026-01-01T00:00:00Z", 1),
            ("2026-01-01T01:00:00Z", 24),
            ("2026-01-01T13:00:00Z", 12),
        ] {
            let wait = until_night(now.parse().unwrap());
            assert_eq!(wait, SignedDuration::from_hours(hours), "{now}");
        }
    }
}
