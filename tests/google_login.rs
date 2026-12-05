use app::models::User;
use laravel::auth::social::{self, Provider};
use laravel::testing::prelude::*;

fn app_with_google() -> Application {
    app::testing::configure()
        .with_envs([
            ("GOOGLE_CLIENT_ID", "test-client.apps.googleusercontent.com"),
            ("GOOGLE_CLIENT_SECRET", "test-placeholder"),
            ("GOOGLE_REDIRECT_URI", "/auth/google/callback"),
        ])
        .create()
}

#[laravel::test(app = app_with_google)]
async fn guests_can_sign_up_and_return_with_the_same_google_account(app: Application) -> laravel::Result<()> {
    let login = app.get("/login").await;
    let page = login.assert_inertia();
    page.equals("googleLoginEnabled", true);

    let social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123")
            .name("Taylor")
            .verified_email("Taylor@example.com"),
    );
    let intended = app.get("/tasks").await;
    let start = app
        .get("/auth/google/redirect")
        .header("X-Inertia", "true")
        .header("X-Inertia-Version", &page.page().version)
        .with_cookies_from(&intended)
        .await;
    start.assert_status(409);
    assert_eq!(
        start.header("x-inertia-location"),
        Some("https://social.fake/google/authorize")
    );
    social.assert_redirected(Provider::GOOGLE);

    let signup = app.get("/auth/google/callback").with_cookies_from(&start).await;
    signup.assert_redirect_to("/tasks").assert_authenticated();
    app.get("/tasks").with_cookies_from(&signup).await.assert_ok();

    let user = User::query()
        .filter(User::email.eq("taylor@example.com"))
        .first_or_fail()
        .await?;
    assert!(user.email_verified_at.is_some());
    assert!(user.password.is_none());
    app.assert_database_has(
        "social_accounts",
        json!({"user_id": user.id, "provider": "google", "provider_id": "google-123"}),
    )
    .await;
    drop(social);
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").verified_email("changed@example.com"),
    );
    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/workspace")
        .assert_authenticated_as(&user);
    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn verified_google_email_links_an_existing_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-456").verified_email(user.email.to_uppercase()),
    );

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/workspace")
        .assert_authenticated_as(&user);
    app.assert_database_count("users", 1).await;
    app.assert_database_has(
        "social_accounts",
        json!({"user_id": user.id, "provider": "google", "provider_id": "google-456"}),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn linking_an_unverified_account_drops_its_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-456").verified_email(&user.email),
    );

    app.get("/auth/google/callback").await.assert_authenticated_as(&user);

    let user = User::query().filter(User::id.eq(user.id)).first_or_fail().await?;
    assert!(user.password.is_none());
    assert!(user.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn another_google_account_with_the_same_email_is_refused(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let first = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-first").verified_email(&user.email),
    );
    app.get("/auth/google/callback").await.assert_authenticated_as(&user);
    drop(first);

    let _second = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-second").verified_email(&user.email),
    );
    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    app.assert_database_count("social_accounts", 1).await;

    Ok(())
}

#[laravel::test]
async fn unverified_email_cannot_create_a_google_account(app: Application) {
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-789").unverified_email("unverified@example.com"),
    );

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    app.assert_database_count("users", 0).await;
    app.assert_database_count("social_accounts", 0).await;
}

#[laravel::test(app = app_with_google)]
async fn callback_requires_a_login_started_in_the_same_session(app: Application) {
    app.get("/auth/google/callback?code=invalid&state=unrelated")
        .await
        .assert_status(403)
        .assert_guest();
}

#[laravel::test]
async fn guests_can_return_to_login_after_cancelling_google(app: Application) {
    let _social = social::fake().denied(Provider::GOOGLE);
    let callback = app.get("/auth/google/callback").await;

    callback.assert_redirect_to("/login").assert_guest();
    app.get("/login")
        .with_cookies_from(&callback)
        .await
        .assert_inertia()
        .equals("status", "Google ログインをキャンセルしました。");
}
