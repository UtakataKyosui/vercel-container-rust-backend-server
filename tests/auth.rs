use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn registration_starts_a_session(app: Application) {
    app.get("/register").await.assert_inertia().component("Auth/Register");

    let registration = app
        .post("/register")
        .form([
            ("name", "Taylor"),
            ("email", "Taylor@example.com"),
            ("password", "a-long-test-password"),
            ("password_confirmation", "a-long-test-password"),
        ])
        .await;

    registration.assert_redirect_to("/workspace").assert_authenticated();
    app.assert_database_has("users", json!({"email": "taylor@example.com"}))
        .await;
    app.get("/tasks").with_cookies_from(&registration).await.assert_ok();
}

#[laravel::test]
async fn login_and_logout_control_access_to_the_workspace(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/workspace").await.assert_redirect_to("/login");
    app.get("/login").await.assert_inertia().component("Auth/Login");
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "incorrect")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/workspace").assert_authenticated_as(&user);

    let logout = app.post("/logout").with_cookies_from(&login).await;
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
