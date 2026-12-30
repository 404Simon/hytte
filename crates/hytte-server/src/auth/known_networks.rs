use ipnet::IpNet;
use sqlx::SqlitePool;

use crate::users::{Email, UserId};

pub async fn remember(db: &SqlitePool, user_id: UserId, network: IpNet) -> sqlx::Result<()> {
    let network = network.to_string();
    sqlx::query!(
        "INSERT INTO known_networks (user_id, network) VALUES (?, ?)
         ON CONFLICT DO UPDATE SET last_login_at = unixepoch()",
        user_id,
        network
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn is_known(db: &SqlitePool, email: &Email, network: IpNet) -> sqlx::Result<bool> {
    let network = network.to_string();
    sqlx::query_scalar!(
        r#"SELECT EXISTS(
             SELECT 1 FROM known_networks JOIN users ON users.id = user_id
             WHERE email = ? AND network = ?
           ) AS "exists: bool""#,
        email,
        network
    )
    .fetch_one(db)
    .await
}

pub async fn delete_old(db: &SqlitePool) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM known_networks WHERE last_login_at <= unixepoch('now', '-90 days')")
        .execute(db)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn networks_are_forgotten_after_90_days() {
        let dir = tempfile::tempdir().unwrap();
        let db = crate::db::open(dir.path()).await.unwrap();
        sqlx::raw_sql(
            "INSERT INTO users (id, email, name, password_hash, role, language)
             VALUES (x'01', 'ada@example.org', 'Ada', '', 'admin', 'en');
             INSERT INTO known_networks (user_id, network, last_login_at) VALUES
               (x'01', '192.0.2.1/32', unixepoch('now', '-89 days')),
               (x'01', '192.0.2.2/32', unixepoch('now', '-90 days'));",
        )
        .execute(&db)
        .await
        .unwrap();

        delete_old(&db).await.unwrap();

        let ada = "ada@example.org".parse().unwrap();
        for (network, expected) in [("192.0.2.1/32", true), ("192.0.2.2/32", false)] {
            let known = is_known(&db, &ada, network.parse().unwrap()).await;
            assert_eq!(known.unwrap(), expected, "{network}");
        }
    }
}
