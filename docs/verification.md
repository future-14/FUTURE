# Verification report

Tested on 17 December 2026 with Windows, Rust 1.100.1 and the installed XAMPP MariaDB 10.11.19 service. This is a local application review. It does not certify a future hosting environment or guarantee immunity from attacks.

## Automated checks

| Suite | Passed | Coverage |
| --- | ---: | --- |
| `src/projects.rs` | 3 | Folder creation, renaming, removal, private files, catalog ordering, escaped descriptions, unique project IDs and NodeEye demo selection |
| `tests/validation.rs` | 9 | Unicode names, boundary lengths, malformed bodies, missing, duplicate and unknown fields, consent, control characters, email syntax |
| `tests/http.rs` | 18 | Scan script order, profile content, welcome button, skills, project feed, private paths, host and origin checks, methods, body size and type, response privacy, header policy, storage failures, assets, navigation, profile data, icon-only social links, conflicting headers, cache controls, throttling, public and local SEO settings |
| `tests/scan.test.mjs` | 4 | Click, progress, reveal, direct links, reduced motion and timeout fallback |
| `tests/mysql.rs` | 5 | Restricted database access, duplicates, sender limits, concurrent writes and global submission limit |

Rust tests use HTTP requests against the local router and transactional writes against XAMPP. Rolled-back tests may leave gaps in auto-increment IDs. Clippy ran with warnings treated as errors. Cargo Audit checked the locked dependency set against RustSec. The initial SQLite prototype was updated after an advisory and then replaced by the requested XAMPP MySQL backend. SQLite is absent from the final backend.

## Manual checks

- On 18 December, verified the welcome screen, profile alignment and live project addition without a reload.

- Compared the desktop and narrow layouts against the supplied design. Verified navigation, animation controls, profile sections, education and certifications.
- Checked the document width at 320, 375, 390, 430, 700, 768, 1024 and 1440 pixels in the browser. Tested mobile navigation.
- Checked NodeEye’s online and offline sample readings and the dialog close action.
- Verified that a malformed email and unchecked consent stop submission. A whitespace-only message produced a server validation error.
- Submitted a labeled local test message, saw the success response and confirmed the form cleared. Repeated the submission and saw a duplicate warning. Verified a single row in the phpMyAdmin inbox.
- Reviewed the parameter-bound procedure invocation, account grant, lack of a public inbox route, secret exclusion and static file directory boundaries.

## Controls and limits

- Requests must be JSON, no larger than 20 KiB. The server checks names, email addresses, messages of 10–3,000 characters and a true consent flag.
- Database writes use bound parameters. An InnoDB lock serializes checks and inserts. A matching email and message within a minute is rejected. The application limits contact requests to 120 attempts per minute per process, including invalid requests. The database caps are three accepted messages per address per ten minutes and 60 globally per minute.
- These quotas govern stored messages. An internet deployment also needs ingress limits, monitoring and a recovery plan. The current configuration has no public TLS endpoint. No external systems were scanned and no load test was run.
- The app has no inbox read grant. XAMPP’s local phpMyAdmin may automatically sign in as a privileged database user. Anyone with access to that local service may be able to manage the database. Keep it on a trusted machine and shut it down when unused.
- Choose a retention period before taking real inquiries. Restrict access to the local connection file and secure backups.
- Search rankings, live indexing, public DNS and production HTTPS have not been tested.

The review used OWASP guidance on [HTTP headers](https://cheatsheetseries.owasp.org/cheatsheets/HTTP_Headers_Cheat_Sheet.html), [cross-origin request controls](https://cheatsheetseries.owasp.org/cheatsheets/Cross-Site_Request_Forgery_Prevention_Cheat_Sheet.html) and [bound SQL parameters](https://cheatsheetseries.owasp.org/cheatsheets/SQL_Injection_Prevention_Cheat_Sheet.html).

## Security checklist review

| Checklist categories | Scope and handling |
| --- | --- |
| 1, 2. Injection and browser attacks | The API binds input as data. The portfolio never renders saved messages or executes submitted text. Form feedback uses text nodes. Script sources, frames and form targets are restricted. Cross-site submissions and ambiguous input are rejected. There is no spreadsheet export in the app. Treat external CSV exports as untrusted text. |
| 3, 4, 5. Identity, sessions and authorization | The portfolio has no login, cookies, sessions, tokens or authenticated resources. There is no message retrieval or modification route. Database administration is a separate privileged local service. |
| 6, 7. Server and API | Only the JSON contact endpoint accepts writes. There is no URL fetcher, executable template input, upload, XML parser, GraphQL, WebSocket or dynamic redirect. Requests are timed, size-limited and origin-checked. Duplicate keys and unknown fields are rejected. |
| 8, 11. Networks and hosting | Verified loopback listeners for 8787, 3306 and 8091. No cloud deployment or proxy was tested. Public DNS, TLS, firewall rules, denial-of-service mitigation, proxy framing and cloud permissions must be reviewed on the actual host. |
| 9, 12. Exposure and caches | The Rust app serves four static asset directories with type restrictions. It rejects hidden and encoded paths. Errors and API responses use no-store. Other responses must be revalidated. Absolute metadata comes from a validated HTTPS setting. |
| 10. Business logic | There are no payments, carts or subscriptions. Consent, repeat submissions, simultaneous writes and quotas were tested with synthetic data. |
| 13, 14. Supply chain and cryptography | Dependencies are locked, browser assets are local and Cargo Audit found no known advisories in the final lockfile at test time. The setup script uses a system random generator for the local application password. No custom cryptography or on-site password storage is used. |
| 15. AI | The served application has no model, prompt handling, retrieval system or agent tools. |

These checks cover the implemented features. They are not a simulation of every attack in the supplied list. Monitor for newly published advisories, patch the operating system, XAMPP and phpMyAdmin, and limit who can use this computer.
