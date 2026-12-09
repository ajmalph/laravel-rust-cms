# Laravel for Rust CMS

A PostgreSQL-backed CMS built with Laravel for Rust 0.2, Inertia, React, TypeScript, and Tailwind CSS.

## Run locally

Install Rust 1.99 or later, Node.js 22.18 or later as specified in `package.json`, and PostgreSQL. Create a PostgreSQL database for the application.

```sh
cp .env.example .env
npm ci
cargo run -- key:generate
cargo run -- migrate
cargo run -- cms:admin
npm run dev
```

Set `DATABASE_URL` in `.env` before running database commands. Set `APP_URL` to the origin you will use to open the app. Sign in at `/admin/login` with the account created by `cms:admin`. The command prompts for the password without echoing it. New accounts have admin access once permissions are granted through a role or directly.

To deliver password reset messages, configure the mail transport and an actual sender address in `.env`. Laravel queues reset emails. Run a queue worker with `cargo run -- queue:work` when using an asynchronous queue connection. The development script starts the worker.

Run the scheduler in a separate process to promote due scheduled content every minute.

```sh
cargo run -- schedule:work
```

## Administration

The dashboard provides permission-scoped counts and recent activity. User management supports account activation, soft deletion, multiple roles, direct permissions, and reset links. Role assignments and changes affecting the last active super administrator are checked inside transactions.

Content shares the `posts` and `postmeta` tables. Custom content types add field definitions without schema changes. Provide custom fields as a JSON array when creating a type. Each definition supports `field_key`, `label`, `field_type`, `is_required`, `is_translatable`, `default_value`, `options`, and `validation_rules`. Validation rules support `max_length` for text and `min` and `max` for numbers. Field types include `string`, `number`, `boolean`, `date`, `url`, `array`, `object`, `media`, and `rich_text`. Content HTML and rich-text custom fields are sanitized on the server. The public renderer also sanitizes content already stored in the database.

The media library uses Laravel’s private local disk. Preserve that storage across deployments and back it up alongside PostgreSQL. Public asset routes check that an active public post references a file before serving it. Uploads are allowlisted by detected file contents.

## Public integration

| Endpoint | Access |
| --- | --- |
| `GET /api/v1/posts` and `GET /api/v1/search` | Paginated posts and keyword search |
| `GET /api/v1/posts/{type}` | Paginated posts in one enabled public type |
| `GET /api/v1/posts/{type}/{slug}` | Published content and allowlisted SEO metadata |
| `GET /api/v1/menus/{location}` | Active nested menu with public content links |
| `GET /api/v1/taxonomies/{taxonomy}` | Terms used by published public content |
| `GET /api/v1/settings` | Allowlisted public settings |
| `GET /content/{type}/{slug}` | Public content page |
| `GET /sitemap.xml` | Sitemap for the built-in public pages |

Use `language=ar` for Arabic fields with English fallback. List requests accept `page` and `per_page`, and post lists accept `post_type`, `category`, and `q`. List responses include `data` and `pagination` with `page`, `per_page`, and `has_more`. Public content and settings cache keys change when the corresponding PostgreSQL tables are written. Configure the website's maintenance setting to suspend CMS public routes.

## Deployment and verification

For production, use an HTTPS `APP_URL`, `APP_DEBUG=false`, `SESSION_SECURE_COOKIE=true`, and shared database or Redis cache storage. Keep database credentials, `APP_KEY`, mail credentials, and provider tokens in environment configuration. Start the app server, queue worker, and scheduler as separate managed processes. Set the web server's upload size limit to allow the configured CMS upload limit.

Migrations are forward-only. Use a separate PostgreSQL instance or database for tests and set its URL in `.env.testing` or the test command environment.

```sh
cargo fmt --check
cargo clippy --all-targets
cargo test
npm run types:check
npm run check
npm run build
```

Database migrations live under `database/migrations/`. Routes live under `src/routes/`, with resource handlers and middleware under `src/http/`. Reusable access and publishing operations live under `src/actions/`. Administration pages and shared UI live under `resources/js/pages/Admin/` and `resources/js/components/`.

The CMS requires no AI provider. Future AI integrations can be implemented as independent services that use the existing content model.

[Laravel for Rust documentation](https://laravel.com/rust/docs)

### Admin UI

The CMS adapts selected layout, navigation, form, table, dialog, and metric-card components from [TailAdmin React 2.5.1](https://github.com/TailAdmin/free-react-tailwind-admin-dashboard/tree/486ed748b21e032a4432effeca4ef3684fa223d3). The [TailAdmin MIT notice](resources/js/components/tailadmin/LICENSE.md) accompanies the adapted source. The admin shell uses the existing Inertia routes, session actions, and permission props. The frontend dependency versions are the ones listed in `package.json`.
