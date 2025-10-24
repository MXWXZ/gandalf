use crate::{
    HyUuid,
    api::Condition,
    entity::{user_histories, users},
    hyuuid::uuids2strings,
};
use anyhow::{Result, anyhow};
use argon2::{
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
    password_hash::{SaltString, rand_core::OsRng},
};
use derivative::Derivative;
use gandalf_macro::default_viewer;
use sea_orm::{
    ActiveValue::{NotSet, Set},
    DatabaseTransaction,
    prelude::*,
};

pub struct UserViewer;

#[derive(Derivative)]
#[derivative(Default = "new")]
pub struct UserInit<'a> {
    pub avatar: Option<&'a [u8]>,
    pub email: Option<&'a str>,
    pub phone: Option<&'a str>,
    pub address: Option<&'a str>,
    pub full_name: Option<&'a str>,
    pub note: Option<&'a str>,
}

#[derive(Derivative)]
#[derivative(Default = "new")]
pub struct UserUpdate<'a> {
    pub avatar: Option<Option<&'a [u8]>>,
    pub email: Option<Option<&'a str>>,
    pub phone: Option<Option<&'a str>>,
    pub address: Option<Option<&'a str>>,
    pub full_name: Option<Option<&'a str>>,
    pub note: Option<Option<&'a str>>,
}

#[default_viewer(users)]
impl UserViewer {
    /// Hash `pass` using Argon2.
    fn hash_pass(pass: &str) -> Result<String> {
        let argon2 = Argon2::default();
        let salt = SaltString::generate(&mut OsRng);
        Ok(argon2
            .hash_password(pass.as_bytes(), &salt)
            .map_err(|e| anyhow!(e))?
            .to_string())
    }

    /// Find user by `username`.
    /// Return `None` when not found.
    pub async fn find_by_name<C>(db: &C, username: &str) -> Result<Option<users::Model>>
    where
        C: ConnectionTrait,
    {
        users::Entity::find()
            .filter(users::Column::Username.eq(username))
            .one(db)
            .await
            .map_err(Into::into)
    }

    /// Check `username` `password`.
    ///
    /// - If error, return `Err`.
    /// - If `username` not found, return `(false, None)`.
    /// - If `password` not match, return `(false, Some)`.
    /// - If success, return `(true, Some)`.
    pub async fn check_pass<C>(
        db: &C,
        username: &str,
        password: &str,
    ) -> Result<(bool, Option<users::Model>)>
    where
        C: ConnectionTrait,
    {
        let user = Self::find_by_name(db, username).await?;
        match user {
            Some(user) => {
                let hash = PasswordHash::new(&user.password).map_err(|e| anyhow!(e))?;
                if Argon2::default()
                    .verify_password(password.as_bytes(), &hash)
                    .is_ok()
                {
                    Ok((true, Some(user)))
                } else {
                    Ok((false, Some(user)))
                }
            }
            None => Ok((false, None)),
        }
    }

    /// Create new user.
    pub async fn create<C>(
        db: &C,
        username: &str,
        password: &str,
        profile: UserInit<'_>,
    ) -> Result<users::Model>
    where
        C: ConnectionTrait,
    {
        users::ActiveModel {
            username: Set(username.to_owned()),
            password: Set(Self::hash_pass(password)?),
            avatar: profile.avatar.map_or(NotSet, |x| Set(Some(x.to_vec()))),
            email: profile.email.map_or(NotSet, |x| Set(Some(x.to_owned()))),
            phone: profile.phone.map_or(NotSet, |x| Set(Some(x.to_owned()))),
            address: profile.address.map_or(NotSet, |x| Set(Some(x.to_owned()))),
            full_name: profile
                .full_name
                .map_or(NotSet, |x| Set(Some(x.to_owned()))),
            note: profile.note.map_or(NotSet, |x| Set(Some(x.to_owned()))),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(Into::into)
    }

    /// Update user by `uid`.
    ///
    /// User will NOT be kicked.
    pub async fn update(
        db: &DatabaseTransaction,
        uid: &HyUuid,
        username: Option<&str>,
        password: Option<&str>,
        profile: UserUpdate<'_>,
    ) -> Result<Option<users::Model>> {
        match Self::find_by_id(db, uid).await? {
            Some(x) => {
                let mut x: users::ActiveModel = x.into();
                let password = match password {
                    Some(x) => Set(Self::hash_pass(x)?),
                    None => NotSet,
                };
                x.username = username.map_or(NotSet, |x| Set(x.to_owned()));
                x.password = password;
                x.avatar = profile
                    .avatar
                    .map_or(NotSet, |x| Set(x.map(|x| x.to_vec())));
                x.email = profile
                    .email
                    .map_or(NotSet, |x| Set(x.map(ToOwned::to_owned)));
                x.phone = profile
                    .phone
                    .map_or(NotSet, |x| Set(x.map(ToOwned::to_owned)));
                x.address = profile
                    .address
                    .map_or(NotSet, |x| Set(x.map(ToOwned::to_owned)));
                x.full_name = profile
                    .full_name
                    .map_or(NotSet, |x| Set(x.map(ToOwned::to_owned)));
                x.note = profile
                    .note
                    .map_or(NotSet, |x| Set(x.map(ToOwned::to_owned)));
                Ok(Some(x.update(db).await?))
            }
            None => Ok(None),
        }
    }

    pub async fn update_history<C>(
        db: &C,
        uid: &HyUuid,
        cid: Option<&HyUuid>,
        ip: &str,
        user_agent: Option<&str>,
    ) -> Result<user_histories::Model>
    where
        C: ConnectionTrait,
    {
        user_histories::ActiveModel {
            uid: Set(*uid),
            cid: cid.map_or(NotSet, |x| Set(Some(x.to_owned()))),
            ip: Set(ip.to_owned()),
            user_agent: user_agent.map_or(NotSet, |x| Set(Some(x.to_owned()))),
            ..Default::default()
        }
        .insert(db)
        .await
        .map_err(Into::into)
    }

    pub async fn find_history_by_id<C>(
        db: &C,
        id: &HyUuid,
        cond: Condition,
    ) -> Result<(Vec<user_histories::Model>, u64)>
    where
        C: ConnectionTrait,
    {
        cond.select_page(
            user_histories::Entity::find().filter(user_histories::Column::Uid.eq(*id)),
            db,
        )
        .await
    }
}
