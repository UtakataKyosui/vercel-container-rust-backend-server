use app::google_calendar::{self, SCOPE};
use app::models::{Item, SocialAccount, Task, TaskItem, TaskPrerequisite, User};
use laravel::auth::social::{self, Provider, Token};
use laravel::http::{Method, client};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Dates, Timestamp, ToSpan};

fn app_with_google() -> Application {
    app::testing::configure()
        .with_envs([
            ("GOOGLE_CLIENT_ID", "test-client.apps.googleusercontent.com"),
            ("GOOGLE_CLIENT_SECRET", "test-placeholder"),
            ("GOOGLE_REDIRECT_URI", "/auth/google/callback"),
        ])
        .create()
}

fn calendar_token(expires_at: Timestamp) -> Token {
    Token {
        access: "calendar-access".to_owned(),
        refresh: Some("calendar-refresh".to_owned()),
        expires_at: Some(expires_at),
        scopes: vec!["openid".to_owned(), SCOPE.to_owned()],
    }
}

fn consent(provider_id: &str, token: Token) -> social::User {
    let mut profile: social::User = social::User::fake(provider_id)
        .verified_email("taylor@example.com")
        .into();
    profile.token = token;
    profile
}

async fn google_user(token: Option<Token>) -> laravel::Result<(User, SocialAccount)> {
    let user = User::factory().create().await?;
    let account = create!(SocialAccount {
        user_id: user.id,
        provider: Provider::GOOGLE,
        provider_id: "google-123".to_owned(),
        token,
    })
    .await?;
    Ok((user, account))
}

async fn scheduled_task(user: &User) -> laravel::Result<Task> {
    create!(Task {
        user_id: user.id,
        title: "役所で手続きする".to_owned(),
        starts_at: "2026-12-10T01:00:00Z".parse::<Timestamp>().unwrap(),
        ends_at: "2026-12-10T02:30:00Z".parse::<Timestamp>().unwrap(),
    })
    .await
}

async fn reload_account(account: &SocialAccount) -> laravel::Result<SocialAccount> {
    SocialAccount::query()
        .filter(SocialAccount::id.eq(account.id))
        .first_or_fail()
        .await
}

async fn reload_task(task: &Task) -> laravel::Result<Task> {
    Task::query().filter(Task::id.eq(task.id)).first_or_fail().await
}

#[laravel::test(app = app_with_google)]
async fn signed_in_users_connect_their_calendar_and_return_to_the_task(app: Application) -> laravel::Result<()> {
    let (user, account) = google_user(None).await?;
    let task = scheduled_task(&user).await?;
    let edit = format!("/tasks/{}/edit", task.id);
    app.get(&edit)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("calendar_connected", false);

    let social = social::fake().with(
        Provider::GOOGLE,
        consent("google-123", calendar_token(laravel::now().timestamp().plus(1.hour()))),
    );
    let start = app
        .get(format!("/calendar/connection?task={}", task.id))
        .acting_as(&user)
        .await;
    start.assert_redirect();
    social.assert_redirected(Provider::GOOGLE);

    let callback = app
        .get("/auth/google/callback")
        .acting_as(&user)
        .with_cookies_from(&start)
        .await;
    callback.assert_redirect_to(&edit);

    assert!(reload_account(&account).await?.has_calendar_access());
    app.get(&edit)
        .acting_as(&user)
        .with_cookies_from(&callback)
        .await
        .assert_inertia()
        .equals("calendar_connected", true)
        .equals("status", "Google カレンダーと連携しました。");

    Ok(())
}

#[laravel::test(app = app_with_google)]
async fn a_different_google_account_cannot_connect(app: Application) -> laravel::Result<()> {
    let (user, account) = google_user(None).await?;
    let _social = social::fake().with(
        Provider::GOOGLE,
        consent(
            "google-other",
            calendar_token(laravel::now().timestamp().plus(1.hour())),
        ),
    );

    app.get("/auth/google/callback")
        .acting_as(&user)
        .await
        .assert_redirect_to("/tasks");

    assert!(reload_account(&account).await?.token.is_none());
    Ok(())
}

#[laravel::test(app = app_with_google)]
async fn declining_the_calendar_scope_leaves_the_calendar_unconnected(app: Application) -> laravel::Result<()> {
    let (user, account) = google_user(None).await?;
    let token = Token {
        scopes: vec!["openid".to_owned()],
        ..calendar_token(laravel::now().timestamp().plus(1.hour()))
    };
    let _social = social::fake().with(Provider::GOOGLE, consent("google-123", token));

    let callback = app.get("/auth/google/callback").acting_as(&user).await;
    callback.assert_redirect_to("/tasks");

    assert!(!reload_account(&account).await?.has_calendar_access());
    Ok(())
}

#[laravel::test(app = app_with_google)]
async fn the_task_is_created_on_the_calendar_and_later_updated(app: Application) -> laravel::Result<()> {
    let (user, _) = google_user(Some(calendar_token(laravel::now().timestamp().plus(1.hour())))).await?;
    let task = scheduled_task(&user).await?;
    let item = create!(Item {
        user_id: user.id,
        name: "印鑑".to_owned(),
    })
    .await?;
    create!(TaskItem {
        task_id: task.id,
        item_id: item.id,
        quantity: 1,
    })
    .await?;
    let http = client::fake()
        .with("www.googleapis.com/*", json!({ "id": "event-1" }))
        .prevent_stray_requests();

    let save = app
        .put(format!("/tasks/{}/calendar-event", task.id))
        .acting_as(&user)
        .await;
    save.assert_redirect_to(format!("/tasks/{}/edit", task.id));

    http.assert_sent(|request| {
        let body = request.data();
        request.method() == Method::POST
            && request.url() == "https://www.googleapis.com/calendar/v3/calendars/primary/events"
            && request.has_header("authorization", "Bearer calendar-access")
            && body["summary"] == "役所で手続きする"
            && body["start"]["dateTime"] == "2026-12-10T01:00:00Z"
            && body["end"]["dateTime"] == "2026-12-10T02:30:00Z"
            && body["description"]
                .as_str()
                .is_some_and(|text| text.contains("- 印鑑 ×1（未準備）"))
    });
    assert_eq!(reload_task(&task).await?.google_event_id.as_deref(), Some("event-1"));
    app.get(format!("/tasks/{}/edit", task.id))
        .acting_as(&user)
        .with_cookies_from(&save)
        .await
        .assert_inertia()
        .equals("calendar_registered", true)
        .equals("status", "Google カレンダーに登録しました。");

    app.put(format!("/tasks/{}/calendar-event", task.id))
        .acting_as(&user)
        .await
        .assert_redirect();
    http.assert_sent(|request| {
        request.method() == Method::PATCH
            && request.url() == "https://www.googleapis.com/calendar/v3/calendars/primary/events/event-1"
    });
    http.assert_sent_count(2);

    Ok(())
}

#[laravel::test(app = app_with_google)]
async fn an_event_deleted_in_google_is_created_again(app: Application) -> laravel::Result<()> {
    let (user, _) = google_user(Some(calendar_token(laravel::now().timestamp().plus(1.hour())))).await?;
    let mut task = scheduled_task(&user).await?;
    laravel::model::update!(task {
        google_event_id: "gone"
    })
    .await?;
    let _http = client::fake()
        .with("*/events/gone", 410)
        .with("*/events", json!({ "id": "event-2" }))
        .prevent_stray_requests();

    app.put(format!("/tasks/{}/calendar-event", task.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    assert_eq!(reload_task(&task).await?.google_event_id.as_deref(), Some("event-2"));
    Ok(())
}

#[laravel::test(app = app_with_google)]
async fn an_expired_access_token_is_refreshed_first(app: Application) -> laravel::Result<()> {
    let (user, account) = google_user(Some(calendar_token(laravel::now().timestamp().minus(1.minute())))).await?;
    let task = scheduled_task(&user).await?;
    let http = client::fake()
        .with(
            "oauth2.googleapis.com/token",
            json!({ "access_token": "fresh-access", "expires_in": 3599, "token_type": "Bearer" }),
        )
        .with("www.googleapis.com/*", json!({ "id": "event-1" }))
        .prevent_stray_requests();

    app.put(format!("/tasks/{}/calendar-event", task.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    http.assert_sent(|request| {
        request.url() == "https://oauth2.googleapis.com/token"
            && request.data()["grant_type"] == "refresh_token"
            && request.data()["refresh_token"] == "calendar-refresh"
    });
    http.assert_sent(|request| request.has_header("authorization", "Bearer fresh-access"));
    let account = reload_account(&account).await?;
    let token = account.token.as_deref().expect("token is kept");
    assert_eq!(token.access, "fresh-access");
    assert_eq!(token.refresh.as_deref(), Some("calendar-refresh"));
    assert!(token.expires_at.is_some_and(|expires_at| expires_at.is_future()));

    Ok(())
}

#[laravel::test(app = app_with_google)]
async fn a_revoked_refresh_token_disconnects_the_calendar(app: Application) -> laravel::Result<()> {
    let (user, account) = google_user(Some(calendar_token(laravel::now().timestamp().minus(1.minute())))).await?;
    let task = scheduled_task(&user).await?;
    let http = client::fake()
        .with(
            "oauth2.googleapis.com/token",
            client::response().status(400).json(json!({ "error": "invalid_grant" })),
        )
        .prevent_stray_requests();

    let save = app
        .put(format!("/tasks/{}/calendar-event", task.id))
        .acting_as(&user)
        .await;
    save.assert_redirect();

    http.assert_not_sent(|request| request.url().contains("calendar/v3"));
    assert!(reload_account(&account).await?.token.is_none());
    app.get(format!("/tasks/{}/edit", task.id))
        .acting_as(&user)
        .with_cookies_from(&save)
        .await
        .assert_inertia()
        .equals("calendar_connected", false)
        .equals(
            "status",
            "Google カレンダーとの連携が必要です。もう一度連携してください。",
        );

    Ok(())
}

#[laravel::test(app = app_with_google)]
async fn a_task_without_a_schedule_is_not_sent(app: Application) -> laravel::Result<()> {
    let (user, _) = google_user(Some(calendar_token(laravel::now().timestamp().plus(1.hour())))).await?;
    let task = create!(Task {
        user_id: user.id,
        title: "いつかやる".to_owned(),
    })
    .await?;
    let http = client::fake();

    app.put(format!("/tasks/{}/calendar-event", task.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test]
async fn other_users_tasks_cannot_be_sent(app: Application) -> laravel::Result<()> {
    let (owner, _) = google_user(Some(calendar_token(laravel::now().timestamp().plus(1.hour())))).await?;
    let other = User::factory().create().await?;
    let task = scheduled_task(&owner).await?;
    let http = client::fake();

    app.put(format!("/tasks/{}/calendar-event", task.id))
        .acting_as(&other)
        .await
        .assert_not_found();

    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test]
async fn a_schedule_needs_both_times_with_the_end_after_the_start(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = create!(Task {
        user_id: user.id,
        title: "下書き".to_owned(),
    })
    .await?;
    let path = format!("/tasks/{}", task.id);

    app.put(&path)
        .acting_as(&user)
        .form([("title", "下書き"), ("starts_at", "2026-12-10T01:00:00Z")])
        .await
        .assert_invalid(&["ends_at"]);
    app.put(&path)
        .acting_as(&user)
        .form([
            ("title", "下書き"),
            ("starts_at", "2026-12-10T01:00:00Z"),
            ("ends_at", "2026-12-10T00:00:00Z"),
        ])
        .await
        .assert_invalid(&["ends_at"]);
    app.put(&path)
        .acting_as(&user)
        .form([
            ("title", "下書き"),
            ("starts_at", "2026-12-10T01:00:00Z"),
            ("ends_at", "2026-12-10T02:00:00Z"),
        ])
        .await
        .assert_redirect_to("/tasks");

    let task = reload_task(&task).await?;
    assert_eq!(
        task.starts_at.map(|at| at.to_string()).as_deref(),
        Some("2026-12-10T01:00:00Z")
    );
    Ok(())
}

#[laravel::test]
async fn the_description_lists_items_and_prerequisites(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = scheduled_task(&user).await?;
    let before = create!(Task {
        user_id: user.id,
        title: "書類を印刷する".to_owned(),
    })
    .await?;
    create!(TaskPrerequisite {
        task_id: task.id,
        prerequisite_id: before.id,
    })
    .await?;
    for (name, stock, prepared) in [("印鑑", None, true), ("封筒", Some(1), false)] {
        let item = create!(Item {
            user_id: user.id,
            name: name.to_owned(),
            stock,
        })
        .await?;
        create!(TaskItem {
            task_id: task.id,
            item_id: item.id,
            prepared,
            quantity: 2,
        })
        .await?;
    }

    let description = google_calendar::description(&task.required_items().await?, &task.prerequisites().await?);

    assert_eq!(
        description,
        "必要なもの\n- 印鑑 ×2（準備済み）\n- 封筒 ×2（未準備・在庫不足: 在庫 1）\n\n先に済ませるタスク\n- 書類を印刷する（未完了）"
    );
    Ok(())
}

#[laravel::test(app = app_with_google)]
async fn only_the_calendar_connection_asks_for_offline_calendar_access(app: Application) -> laravel::Result<()> {
    let (user, _) = google_user(None).await?;

    let connect = app.get("/calendar/connection").acting_as(&user).await;
    let location = connect.header("location").expect("redirects to Google");
    assert!(location.starts_with("https://accounts.google.com/"), "{location}");
    for parameter in ["access_type=offline", "prompt=consent", "calendar.events"] {
        assert!(location.contains(parameter), "missing {parameter}: {location}");
    }

    let sign_in = app.get("/auth/google/redirect").await;
    let location = sign_in.header("location").expect("redirects to Google");
    assert!(!location.contains("calendar.events"), "{location}");
    assert!(!location.contains("access_type"), "{location}");

    Ok(())
}

#[laravel::test(app = app_with_google)]
async fn a_rejected_access_token_is_refreshed_and_retried_once(app: Application) -> laravel::Result<()> {
    let (user, account) = google_user(Some(calendar_token(laravel::now().timestamp().plus(1.hour())))).await?;
    let task = scheduled_task(&user).await?;
    let http = client::fake()
        .with(
            "oauth2.googleapis.com/token",
            json!({ "access_token": "fresh-access", "expires_in": 3599 }),
        )
        .with(
            "www.googleapis.com/*",
            client::sequence().push(401).push(json!({ "id": "event-1" })),
        )
        .prevent_stray_requests();

    app.put(format!("/tasks/{}/calendar-event", task.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    http.assert_sent(|request| request.has_header("authorization", "Bearer fresh-access"));
    assert_eq!(reload_task(&task).await?.google_event_id.as_deref(), Some("event-1"));
    let account = reload_account(&account).await?;
    assert_eq!(
        account.token.as_deref().map(|token| token.access.as_str()),
        Some("fresh-access")
    );

    Ok(())
}
