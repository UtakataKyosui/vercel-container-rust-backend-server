<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## Local development with Docker

```sh
docker compose up --build
```

Open `http://localhost:8000`. Compose starts a PostgreSQL 18 container, waits for it to accept connections, and runs the migrations before starting Laravel, the queue worker, and Vite. PostgreSQL data persists in a named volume across `docker compose down` and `docker compose up`.

Changes in `src/`, `database/`, and `resources/` are visible inside the app container. Restart the app service to apply new migrations. Rebuild the image after changing dependencies or Vite configuration. Set `DOCKER_APP_KEY` in your shell or `.env` to keep the same local session key across app restarts.

If either host port is occupied, set `DOCKER_HTTP_PORT` or `DOCKER_VITE_PORT` before starting Compose. For example, `DOCKER_HTTP_PORT=18000 DOCKER_VITE_PORT=15173 docker compose up --build` serves the app at `http://localhost:18000`.

## Google sign-in

Users sign in only with Google; there is no password login or registration. Local development needs Google credentials too.

Create a **Web application** OAuth client in [Google Auth Platform](https://console.cloud.google.com/auth/clients). Add `http://localhost:8000/auth/google/callback` as an authorized redirect URI for local development. If you changed `DOCKER_HTTP_PORT`, use the matching port. For a deployment, register its HTTPS `APP_URL` followed by `/auth/google/callback`.

Set `GOOGLE_CLIENT_ID` and `GOOGLE_CLIENT_SECRET` in your local `.env` or the deployment's environment, then run the migrations. If the Google app is in testing mode, add the Google accounts you will use as test users.

On first sign-in, a Google account whose email Google has verified is linked to an existing user with the same email. If that user's email was never verified, their password is cleared first, which also ends their existing sessions. A user who is already linked to one Google account cannot be reached from another.

### Google Calendar

A task with a start and end time can be added to the user's primary Google Calendar from its edit page. The event description lists the task's required items (quantity, whether each is prepared, and any stock shortage) and its prerequisite tasks. Pressing the button again updates the same event, and an event deleted in Google Calendar is created again.

Calendar access is requested separately from sign-in. **Google カレンダーと連携** asks for the `https://www.googleapis.com/auth/calendar.events` scope with offline access and returns to the same `/auth/google/callback`. The callback stores the encrypted tokens only when the consenting Google account is the one linked to the signed-in user. Expired access tokens are refreshed automatically. When Google rejects the refresh token, the stored tokens are dropped and the user is asked to connect again.

To enable it for your OAuth client:

- Enable the [Google Calendar API](https://console.cloud.google.com/apis/library/calendar-json.googleapis.com) in the same Google Cloud project.
- Add the `.../auth/calendar.events` scope under **Data Access** in Google Auth Platform. It is a sensitive scope, so a production app with external users needs Google's verification.
- While the app's publishing status is **Testing**, only test users can consent, and Google expires their refresh tokens after 7 days. Users then connect again from the task page.

## MCP server

The app serves an [MCP](https://modelcontextprotocol.io) endpoint at `POST /api/mcp` with the official Rust SDK ([`rmcp`](https://crates.io/crates/rmcp)), so AI clients can read and edit a user's tasks and items. It runs in the same process and container as the web app.

### Access tokens

Each request carries `Authorization: Bearer <token>`. The token decides whose data the tools see, and tool arguments cannot name another user.

- Open the **MCP** page (`/mcp-tokens`), enter a name, and issue a token. The token (starting with `mcp_`) is shown once.
- The database stores only its SHA-256 digest. Tokens do not expire; choose **無効にする** to revoke one, and the next request with it gets `401`.
- Each authenticated request updates `last_used_at`, which the page shows.

Register the endpoint in Claude Code:

```sh
claude mcp add --transport http task-items https://<your-domain>/api/mcp \
  --header "Authorization: Bearer mcp_..."
```

Keep tokens out of the repository. If Preview uses Vercel Authentication, Vercel blocks `/api/mcp` before the app sees it; use the production domain or add a Protection Bypass for Automation header. Laravel checks the request host against `APP_URL`, so point clients at the production domain or a Preview's branch URL, not a per-deployment URL.

The endpoint is stateless (no `Mcp-Session-Id`) and answers each POST with JSON, so any instance can serve any request. Requests must send `Accept: application/json, text/event-stream`. rmcp's `Host` allowlist is disabled because the bearer token already authenticates the caller and the host differs per deployment.

### Tools

| Tool | Description |
| --- | --- |
| `list_tasks` | Tasks, newest first. `completed` filters by completion state |
| `get_task` | One task with its prerequisite tasks and required items (quantity, prepared, stock) |
| `create_task` | Creates a task. Give both or neither of `starts_at` / `ends_at` (RFC 3339 with an offset) |
| `update_task` | Updates the title, schedule, or completion. Omitted fields are kept. `clear_schedule: true` removes the schedule |
| `delete_task` | Deletes a task and its prerequisite and item links |
| `list_items` | Items, newest first. Filters by exact `category` and case-insensitive `name` substring |
| `get_item` | One item |
| `create_item` | Creates an item (`name`, optional `description` / `category` / `stock`) |
| `update_item` | Updates an item. Omitted fields are kept. `clear_description` / `clear_category` / `clear_stock` remove a value |
| `delete_item` | Deletes an item with its image and task links |

- Input follows the web forms: required titles and names up to 255 characters, descriptions up to 2000, categories up to 100, and stock from 0 to 1,000,000. Text is trimmed, blank optional text is stored as NULL, and categories are deduplicated and comma-joined. Times are stored and returned in UTC.
- An unknown ID, or another user's, returns `task 12 not found` / `item 34 not found` as a tool error.
- `update_task` with `completed` runs the same code as the web app's complete button (`src/actions/task_completion.rs`): completion is refused while prerequisites are incomplete, items are unprepared, or stock is short, and it consumes the stock of tracked items. Reopening restores that stock.
- Item writes and stock changes sync to Google Drive when the user has connected it, as in the web app. A failed sync is logged and does not fail the tool.

### Limitations

- **Google Calendar**: editing a registered task does not update its event. Press the calendar button on the task's edit page to re-register it. After `clear_schedule`, the event stays outdated because the web app cannot register a task without a schedule.
- **Deletion**: the web app has no delete. `delete_task` refuses tasks registered in Google Calendar, since their events would be orphaned. Deleting an item leaves its `item-<id>.json` / `item-<id>.jpg` in Google Drive.
- **Images**: items report only `has_image`; images cannot be added or removed.
- **Links**: prerequisite tasks and required items can be read with `get_task` but not added, removed, or marked prepared.

### Follow-up work

- **Edit prerequisite and required-item links (related to #7).** Add and remove prerequisite tasks, refusing self-links, cycles (same check as `Task::dependent_ids`), and duplicates. Add and remove required items and update their quantity and prepared state.
- **OAuth authorization.** Static tokens only work with clients that let you set headers, such as Claude Code or Cursor. Clients that authorize in the browser, such as claude.ai custom connectors, need the MCP authorization spec (OAuth 2.1). Replace the token lookup in `src/http/handlers/mcp.rs` with access-token verification, serve `/.well-known/oauth-protected-resource`, and provide an authorization server backed by Google sign-in or an external IdP.

## Deploying to Vercel

Vercel detects `Dockerfile.vercel` at the project root. The image runs the release binary with prebuilt Vite assets and listens on `PORT`, which defaults to `80`. [Vercel container deployment guide](https://vercel.com/kb/guide/docker)

Connect this repository through Vercel for GitHub and set the Production branch to `main`. Vercel builds each push to `main` automatically. Require the `CI Gate` GitHub check in Vercel Deployment Checks to release the build after CI passes. Also require `CI Gate` and pull requests in the GitHub ruleset for `main`. Require branches to be up to date or use a merge queue. [Vercel Git integration](https://vercel.com/docs/git/vercel-for-github) · [Vercel Deployment Checks](https://vercel.com/docs/deployment-checks)

Connect a PostgreSQL integration such as Neon to the Vercel project. The app reads `DATABASE_URL` at runtime. Neon supplies that variable when connected. Set `APP_KEY` to a generated key for the target environment and `APP_URL` to the HTTPS URL you will use to access it. Laravel checks the request host against `APP_URL` in production. In Preview, leave `APP_URL` unset: the container derives it from the branch URL (`VERCEL_BRANCH_URL`) at startup, so open the Preview through the branch URL rather than the per-deployment URL. This needs **Automatically expose System Environment Variables** enabled in the project settings. [Postgres on Vercel](https://vercel.com/docs/postgres) · [Neon on Vercel](https://vercel.com/marketplace/neon)

Pushes to `main` apply pending migrations to the production database in the `Migrate production database` job of the `CI` workflow. `CI Gate` waits for it, so Vercel releases a build only after its migrations succeed. Create a GitHub Environment named `production` with the secrets `DATABASE_URL_UNPOOLED` (for Neon, the direct connection string) and `APP_KEY`. Migrations run before the new build is released, so keep them backward compatible with the running version: add columns and tables first, and remove them in a later release.

For another target database, or to run them by hand, run migrations once against the target database before serving traffic. For Neon, use the direct connection string (`DATABASE_URL_UNPOOLED`) as `DATABASE_URL` for this command. Export the target environment's `DATABASE_URL` and `APP_KEY` in your shell before running the migration.

```sh
docker build -f Dockerfile.vercel -t laravel-vercel .
docker run --rm laravel-vercel /usr/local/bin/laravel-app key:generate --show
docker run --rm -e DATABASE_URL -e APP_KEY laravel-vercel /usr/local/bin/laravel-app migrate --force
```

### Item images

Item images are stored in the `item_images` table, so they survive container redeploys without object storage. Uploads are resized to at most 1024px on the longest side and re-encoded as JPEG (transparent areas become white). The list shows them as thumbnails and the detail page at full size, both from `GET /items/{item}/image`, which only serves the owner's items.

### Google Drive item sync

Enable the [Google Drive API](https://console.cloud.google.com/apis/library/drive.googleapis.com) and register `/auth/google-drive/callback` on your application URL as an authorized redirect URI. For local development, use `http://localhost:8000/auth/google-drive/callback`. Set `GOOGLE_DRIVE_CLIENT_ID` and `GOOGLE_DRIVE_CLIENT_SECRET` to the web OAuth client's credentials. You can use the same client as Google sign-in. The connection uses `openid` to verify the Google account and [`drive.file`](https://developers.google.com/workspace/drive/api/guides/api-specific-auth) to manage files created by the app. Run the database migrations and keep `APP_KEY` stable so the app can decrypt stored refresh tokens.

Sign in with Google and choose **Google Drive と連携** on the Items page to create **タスク管理 - アイテム** in My Drive and sync existing items. Each item has an `item-<id>.json` file and, when it has an image, an `item-<id>.jpg` file. Item saves and task stock changes update Drive after the database commits. Removing an image sends its Drive copy to the trash. If Drive is unavailable, the app keeps the database change and shows a message. **すべて同期** retries from the current database state. The database is the source of truth and the sync runs from the app to Drive.

### Preview from a GitHub Actions build

The `Vercel container preview` workflow builds `Dockerfile.vercel` with Buildx and caches intermediate layers in GitHub Actions. Pull requests that change build inputs run the build and check `/up` and `/api/version` locally in the runner. A manual run on `main` pushes the image to Vercel Container Registry (VCR) and deploys a Preview using a minimal Dockerfile that references the image by digest. The run summary records the Preview URL and image digest, and the job checks `/up` on the deployed container.

To enable manual Preview runs, configure the following:

- Create a VCR read/write OIDC policy for this repository's `.github/workflows/vercel-preview.yml` on `refs/heads/main` and scope it to the target project. [GitHub Actions authentication for VCR](https://vercel.com/docs/container-registry/github-actions)
- Create a Vercel CLI OIDC policy for the same workflow, branch, and project that allows `deploy`. [Vercel CLI authentication with OIDC](https://vercel.com/docs/cli/oidc)
- Set the GitHub Actions variables `VERCEL_TEAM_ID`, `VERCEL_PROJECT_ID`, and `VERCEL_VCR_REPOSITORY`. Use a repository reference such as `vcr.vercel.com/team-slug/project-slug/ci-preview` in the target project.
- If Preview uses Deployment Protection, set the GitHub Actions secret `VERCEL_AUTOMATION_BYPASS_SECRET` for the health check. Configure `APP_KEY`, `APP_URL`, and `DATABASE_URL` for Preview in Vercel before testing application pages. [Protection Bypass for Automation](https://vercel.com/docs/deployment-protection/methods-to-bypass-deployment-protection)

Run the workflow from **Actions → Vercel container preview → Run workflow** with `main` selected. Compare the Buildx step on two runs in the same branch scope. Look for `CACHED` on the Cargo fetch and dependency build steps on the second run. The existing Git integration continues to deploy production.

## Continuous integration

GitHub Actions runs for PRs targeting `main`, merge queues, and pushes to `main`. A new push cancels the previous CI run for the same PR or branch. Rust and TypeScript run lint, formatting checks, and unit tests in parallel. Once both pass, integration builds production frontend assets, runs the HTTP tests against PostgreSQL, and checks `Dockerfile.vercel`.

CI runs each suite only when it lacks a successful result for the exact set of inputs. The keys include source paths and content, lockfiles, and the workflow, so unrelated changes reuse verified results. On a cache miss the affected crate or frontend project runs as a unit because lint, type checking, and tests can depend on unchanged files. The first run or an expired cache reruns the corresponding suite. GitHub scopes PR caches to that PR, so the first push to `main` with new inputs verifies them in the production branch's cache scope.

## About Laravel

Laravel for Rust is a full-stack web framework built for ambitious applications. We believe building software should be a productive, rewarding experience from day one. Laravel gives you everything you need out of the box by handling the foundational pieces of modern web development, such as:

- [Simple, fast routing engine](https://laravel.com/rust/docs/routing).
- Modern frontends in React or Vue with [Inertia](https://laravel.com/rust/docs/inertia).
- Expressive [request validation](https://laravel.com/rust/docs/validation).
- Multiple back-ends for [session](https://laravel.com/rust/docs/session) and [cache](https://laravel.com/rust/docs/cache) storage.
- Expressive, intuitive [database ORM](https://laravel.com/rust/docs/models).
- Database agnostic [schema migrations](https://laravel.com/rust/docs/migrations).
- [Robust background job processing](https://laravel.com/rust/docs/queues).
- [Concurrent task management](https://laravel.com/rust/docs/tasks).
- [Durable, fault-tolerant workflows](https://laravel.com/rust/docs/workflows).
- [Real-time event broadcasting](https://laravel.com/rust/docs/broadcasting).

Laravel is accessible, powerful, and provides tools required for large, robust applications.

## Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

Please review [our security policy](https://github.com/laravel/rust/security/policy) on how to report security vulnerabilities.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).
