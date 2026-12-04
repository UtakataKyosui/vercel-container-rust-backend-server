use laravel::auth::social::{self, Provider};
use laravel::db;
use laravel::model::{create, model};
use laravel::time::Timestamp;

use super::User;

#[model]
pub struct SocialAccount {
    pub id: u64,
    pub user_id: u64,
    pub provider: Provider,
    pub provider_id: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl SocialAccount {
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
        let name: String = profile
            .name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .unwrap_or(&email)
            .chars()
            .take(255)
            .collect();

        let result = db::transaction(async |_| {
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
        .await;

        match result {
            Ok(user) => Ok(Some(user)),
            // A concurrent signup may have linked this identity while we were creating it.
            Err(error) if db::is_unique_violation(&error) => Self::find_user(profile).await,
            Err(error) => Err(error),
        }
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
