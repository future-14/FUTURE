# FUTURE · Bhabishya Regmi

A single-page cybersecurity portfolio for a final-year student at Herald College Kathmandu. The site features NodeEye, an interactive illustration using three sample endpoints. There is no access to real endpoints. GitHub and LinkedIn links go to Bhabishya’s profiles.

## Open on the configured Windows PC

Run PowerShell in the folder containing `Cargo.toml`.

```powershell
.\scripts\start-local.ps1
```

- [Portfolio](http://127.0.0.1:8787/)
- [Inquiry inbox in phpMyAdmin](http://127.0.0.1:8091/index.php?route=/sql&db=future_portfolio&table=inquiries&pos=0)
- [Health check](http://127.0.0.1:8787/api/health)

The start script reuses existing local listeners on ports 3306 and 8091. It launches the optimized Rust app on port 8787. After editing the HTML or Rust source, rebuild from this folder.

```powershell
.\scripts\stop-local.ps1
.\scripts\start-local.ps1 -Build
```

The stop script stops only the portfolio executable. MySQL and phpMyAdmin run separately. The XAMPP installation here uses MariaDB 10.11. The PHP server on port 8091 is for local database administration only. The application is written in Rust with Axum, Tokio and SQLx.

## On a fresh installation

Install stable Rust with the Windows build tools and XAMPP with MariaDB and phpMyAdmin. Use a dedicated local environment. Start XAMPP MySQL on the loopback interface. The setup script expects a fresh database and account name. Use `-PromptForPassword` if your local database administrator requires a password.

```powershell
.\scripts\setup-database.ps1
.\scripts\start-local.ps1 -Build
```

The setup script creates `future_portfolio`, grants the local `future_form` account permission to execute one procedure, and creates a private `.env` with a random password. Keep that file local. The source archive excludes it. An existing connection can instead be supplied via `DATABASE_URL` in the environment. For development on an existing database, use `cargo run --locked` when port 8787 is free.

## Project folder

Drop one folder per project inside [projects/](projects/). New cards appear automatically. Folder titles are public. See [project instructions](projects/README.md) for drafts and optional descriptions.

## Source guide

| Location | Purpose |
| --- | --- |
| `src/main.rs`, `src/server.rs` | Rust listener, routes and policy headers |
| `src/site.rs` | HTML, trusted origins, crawlers and public sitemap |
| `src/contact.rs`, `src/database.rs` | Input checks and transactional MySQL calls |
| `public/index.html` | Page layout, social links and structured data |
| `projects/` | Project catalog and separate private source folders |
| `src/projects.rs`, `templates/` | Rust card rendering, shared card template and NodeEye preview |
| `public/css/`, `public/js/` | Responsive design, effects, navigation, NodeEye demo and form |
| `public/images/`, `public/fonts/` | Local assets and font licenses |
| `database/schema.sql` | InnoDB tables, limits and write procedure |
| `tests/` | HTTP, validation and database tests |
| `scripts/` | Setup, start and stop helpers |
| `docs/` | Test report, deployment notes and asset credits |

## Contact and privacy

Use the **Browse** tab of `future_portfolio.inquiries` to read messages. There is no public read API or email delivery service. The administrator can see the submitted name, email, message, consent and timestamp. One clearly labeled browser verification message was saved on the configured PC. The other transaction tests roll back.

## Tests

```powershell
cargo test --locked
cargo test --locked -- --include-ignored
cargo clippy --locked --all-targets -- -D warnings
node --test tests/scan.test.mjs
cargo audit
```

The second command includes the five live database checks. Run it only against a local test instance with the supplied procedure and restricted account. The optional audit command uses cargo-audit and requires access to the RustSec advisory database. See the [test report](docs/verification.md) for coverage.

## Search visibility and hosting

Local mode sends a noindex directive and disallows crawling. To publish in the future, use a host that can run the native Rust executable. Keep MySQL on the same protected host. The current SQLx configuration is for local connections without transport encryption. Do not expose phpMyAdmin, XAMPP or the MySQL port. Use an HTTPS reverse proxy with the original Host header, connection limits and request timeouts. Set `PUBLIC_ORIGIN` to the final HTTPS origin without a path, then restart the Rust service. Test with that host through the proxy. The local launcher is intended for local mode.

The public configuration enables a canonical URL, search indexing, social preview URLs, a one-page sitemap and robots.txt. Verify the live URL and sitemap in Search Console after publishing. See Google’s [profile markup guide](https://developers.google.com/search/docs/appearance/structured-data/profile-page) and [sitemap guide](https://developers.google.com/search/docs/crawling-indexing/sitemaps/build-sitemap).

## Profile preview

Open the homepage without a section link to try Scan Profile. The animation in `public/js/scan.js` is decorative. It uses the local portrait and collects no visitor data. Direct section links skip it. The scan tests run with Node.js 22 or newer and use only built-in modules.


## Deploy the static portfolio on Vercel

Import `future-14/FUTURE` from the repository root after pushing the desired commit. Use the Other preset and keep the build and output settings from `vercel.json`. Enable Vercel system environment variables. Production uses `VERCEL_PROJECT_PRODUCTION_URL` by default. For a custom domain set `PUBLIC_ORIGIN` to its HTTPS origin without a trailing slash. Preview builds discourage indexing.

Only `vercel-site/` is published. This build renders the project catalog and NodeEye demo, and directs inquiries to LinkedIn. The Rust contact endpoint and database stay local. Do not upload your .env, configure DATABASE_URL on Vercel or expose XAMPP.

Run `npm ci` and `npm test` with Chrome installed for responsive, keyboard, demo and axe accessibility checks. For bundled Chromium run `npx playwright install chromium` and set BROWSER_CHANNEL to chromium. Run `npm run build` to generate just the static files.
