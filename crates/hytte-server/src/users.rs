use std::str::FromStr;

use anyhow::Context;
use email_address::EmailAddress;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::auth::password::NewPassword;

#[derive(Clone, Copy, Debug, Serialize, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct UserId(Uuid);

#[derive(Clone, Debug, Serialize, Deserialize, sqlx::Type)]
#[serde(try_from = "String")]
#[sqlx(transparent)]
pub struct Email(String);

impl Email {
    fn local_part(&self) -> &str {
        self.0.rsplit_once('@').map_or(&self.0, |(local, _)| local)
    }
}

impl FromStr for Email {
    type Err = email_address::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let address = EmailAddress::from_str(value.trim())?;
        Ok(Self(address.email().to_lowercase()))
    }
}

impl TryFrom<String> for Email {
    type Error = email_address::Error;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

#[derive(Clone, Copy, Debug, Serialize, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase")]
pub enum Role {
    Admin,
    Member,
}

#[derive(Serialize)]
pub struct User {
    pub id: UserId,
    pub email: Email,
    pub name: String,
    pub role: Role,
}

pub struct FirstAdmin {
    pub email: Email,
    pub password: NewPassword,
}

pub async fn ensure_admin(db: &SqlitePool, admin: Option<FirstAdmin>) -> anyhow::Result<()> {
    let has_users = sqlx::query_scalar!(r#"SELECT EXISTS(SELECT 1 FROM users) AS "exists: bool""#)
        .fetch_one(db)
        .await?;
    if has_users {
        return Ok(());
    }
    let FirstAdmin { email, password } =
        admin.context("the first start needs HYTTE_ADMIN_EMAIL and HYTTE_ADMIN_PASSWORD")?;
    let id = UserId(Uuid::now_v7());
    let name = email.local_part();
    let password_hash = password.hash().await?;
    sqlx::query!(
        "INSERT INTO users (id, email, name, password_hash, role) VALUES (?, ?, ?, ?, ?)",
        id,
        email,
        name,
        password_hash,
        Role::Admin
    )
    .execute(db)
    .await?;
    Ok(())
}
