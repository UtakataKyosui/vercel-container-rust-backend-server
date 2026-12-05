use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn password_login_and_registration_are_not_available(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login").await.assert_inertia().component("Auth/Login");
    app.get("/register").await.assert_not_found();
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_status(405);

    Ok(())
}

#[laravel::test]
async fn logout_ends_access_to_the_workspace(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/workspace").await.assert_redirect_to("/login");
    app.get("/workspace")
        .acting_as(&user)
        .await
        .assert_redirect_to("/tasks");

    let logout = app.post("/logout").acting_as(&user).await;
    logout.assert_redirect_to("/login").assert_guest();
    app.get("/workspace")
        .with_cookies_from(&logout)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn redirects_use_https_behind_a_tls_terminating_proxy(app: Application) {
    let response = app.get("/workspace").header("x-forwarded-proto", "https").await;

    response.assert_redirect();
    let location = response.header("location").expect("redirect has a location");
    assert!(location.starts_with("https://"), "unexpected location: {location}");
}
