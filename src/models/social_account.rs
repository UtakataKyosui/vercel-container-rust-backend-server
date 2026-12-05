use laravel::auth::social::{self, Provider, Token};
use laravel::crypt::Encrypted;
use laravel::db;
use laravel::hash::PasswordHash;
use laravel::model::{create, model, update};
use laravel::time::Timestamp;

use super::User;
use crate::google_calendar;

#[model]
pub struct SocialAccount {
    pub id: u64,
    pub user_id: u64,
    pub provider: Provider,
    pub provider_id: String,
    #[serde(skip)]
    pub token: Option<Encrypted<Token>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl SocialAccount {
    /// Finds the user linked to this identity, links an existing user by verified email, or
    /// creates one. Returns None when the provider did not verify an email address.
    pub async fn sign_in(profile: &social::User) -> laravel::Result<Option<User>> {
        if let Some(user) = Self::find_user(profile).await? {
            return Ok(Some(user));
        }

        let Some(email) = profile
            .verified_email()
            .map(str::to_lowercase)
            .filter(|email| !email.is_empty() && email.chars().count() <= 255)
        else {
            return Ok(None);
        };

        let result = match User::first_where(User::email.eq(&email)).await? {
            Some(user) => Self::link(user, profile).await,
            None => Self::register(email, profile).await,
        };

        match result {
            Ok(user) => Ok(Some(user)),
            // A concurrent sign-in may have linked this identity, or the user already has another account at this provider...
            Err(error) if db::is_unique_violation(&error) => Self::find_user(profile).await,
            Err(error) => Err(error),
        }
    }

    pub async fn google_for(user_id: u64) -> laravel::Result<Option<Self>> {
        Self::first_where(Self::user_id.eq(user_id) & Self::provider.eq(Provider::GOOGLE)).await
    }

    pub fn has_calendar_access(&self) -> bool {
        self.token.as_deref().is_some_and(google_calendar::is_granted)
    }

    /// Stores the tokens from a calendar consent, but only for the Google account already linked to this user.
    pub async fn connect_calendar(user: &User, profile: &social::User) -> laravel::Result<bool> {
        let Some(mut account) = Self::google_for(user.id).await? else {
            return Ok(false);
        };
        if account.provider_id != profile.id {
            return Ok(false);
        }

        update!(account {
            token: profile.token.clone()
        })
        .await?;
        Ok(true)
    }

    pub async fn disconnect_calendar(&mut self) -> laravel::Result<()> {
        update!(self { token: None::<Token> }).await?;
        Ok(())
    }

    async fn link(mut user: User, profile: &social::User) -> laravel::Result<User> {
        db::transaction(async |_| {
            // Whoever registered this unverified address may not own it, so drop their password and sessions...
            if user.email_verified_at.is_none() {
                update!(user {
                    password: None::<PasswordHash>,
                    email_verified_at: laravel::now(),
                })
                .await?;
            }
            create!(SocialAccount {
                user_id: user.id,
                provider: &profile.provider,
                provider_id: &profile.id,
            })
            .await?;
            Ok(user)
        })
        .await
    }

    async fn register(email: String, profile: &social::User) -> laravel::Result<User> {
        let name: String = profile
            .name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .unwrap_or(&email)
            .chars()
            .take(255)
            .collect();

        db::transaction(async |_| {
            let user = create!(User {
                name,
                email,
                email_verified_at: laravel::now(),
            })
            .await?;
            create!(SocialAccount {
                user_id: user.id,
                provider: &profile.provider,
                provider_id: &profile.id,
            })
            .await?;
            Ok(user)
        })
        .await
    }

    async fn find_user(profile: &social::User) -> laravel::Result<Option<User>> {
        let account =
            Self::first_where(Self::provider.eq(&profile.provider) & Self::provider_id.eq(&profile.id)).await?;
        match account {
            Some(account) => Ok(Some(
                User::query()
                    .filter(User::id.eq(account.user_id))
                    .first_or_fail()
                    .await?,
            )),
            None => Ok(None),
        }
    }
}
