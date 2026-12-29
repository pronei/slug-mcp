# Changelog

## [Unreleased]

### Fixed — canary failures of 2026-11-27
- **`get_beach_water_quality`**: when the requested window has no samples, the tool now widens to 90 days and says so, instead of answering "No recent samples found". data.ca.gov republishes BeachWatch in batches that can run a month behind (newest sample 2026-10-28 on 2026-11-27), which left the default 30-day window empty.
- **Library canary**: a closed day and a broken LibCal parser both print "No open rooms parsed", so the canary now looks up to a week ahead and fails only when no day has a bookable room. It failed on the Thanksgiving closure.

### Fixed — daily canary alerts (2026-12-28)
- **Blank API keys count as unset.** An empty `SLUG_MCP_BUSTIME_KEY` made the server call BusTime with no key and fail; it now gives the "not configured" text. Applies to all five keys.
- **Canaries accept closures**: the dining canary asks for every hall and passes when all are closed, the bus canary passes on "No service scheduled", and the CHP canary passes when the tool reports CHP's broken feed copy.
- **Fewer notifications**: a failing canary is re-run twice, three minutes apart. The `canary` issue is edited in place, with a comment only for a newly failing canary, and the run no longer fails (which emailed every day).

### Added — CI, coverage, Dependabot and live canaries (2026-11-19)
- **GitHub Actions CI** (`.github/workflows/ci.yml`): rustfmt, clippy (`-D warnings`) and the test suite (unit tests plus `tests/mcp_protocol.rs`) on both feature sets, an MSRV check on Rust 1.89, `cargo deny` (licenses, bans and sources block; new advisories are reported without blocking PRs), and coverage via `cargo-llvm-cov`, uploaded to Codecov and the job summary. Callable with `workflow_call`, so the Fly deploy can gate on it.
- **Live upstream canaries** (`tests/live_canary.rs`, all `#[ignore]`): one test per public tool against its real upstream. Each asserts the output markers its formatter promises and that no raw HTML entity reaches the model; the group-exercise canary also checks the schedule is for the current quarter. Three tests chain ids (menu → nutrition, occupancy → schedule, requirements → progress). A failure's first line names the tool, what broke, and the adapter file and upstream from the `ADAPTERS` table. `SLUG_MCP_CANARY_URL` points the same tests at a deployed server.
- **Daily canary workflow** (`.github/workflows/canary.yml`): runs the canaries against the local build and the hosted Fly server every morning and keeps one `canary` issue per target open while anything fails, closing it when all pass.
- **Dependabot** (`.github/dependabot.yml`): weekly grouped Cargo minor/patch bumps with a 7-day cooldown, grouped Actions bumps, and Docker base-image bumps.
- `rust-version = "1.89"` and `license = "MIT"` in `Cargo.toml`, a `deny.toml` policy, and `.config/nextest.toml` profiles (`ci`, `live`) with JUnit output.

### Changed — dependencies (2026-11-19, 2026-11-23)
- **rmcp 3.5.1 → 3.11.0, tokio 1.53.1 → 1.54.1, ctutils 0.4.2 → 0.4.8.** This clears five RustSec advisories. The one that mattered most is RUSTSEC-2026-0461, an unbounded tool-schema cache in the Streamable HTTP server transport that the hosted server uses. The others: -0457 and -0462 in rmcp's OAuth and HTTP clients, which only the tests use; -0386, `AsyncFd` unsoundness in tokio; and -0385, non-constant-time comparisons in the auth crypto stack. `chrono` and `chrono-tz` stay flagged as unmaintained (RUSTSEC-2026-0543, -0555), and neither has a newer release.
- **url 2.5.8 → 2.5.9, cookie 0.18.2 → 0.18.3** (2026-11-23). This fixes RUSTSEC-2026-0592, a stack overflow in `Url::origin()` on nested `blob:` URLs, and RUSTSEC-2026-0594, private-cookie nonces that can repeat after a fork. Neither function is called by slug-mcp or rmcp's server transport.

### Removed — `search_outdoors` (2026-11-19)
- The OpenStreetMap search for trails, peaks, viewpoints, water and restrooms, and parking is gone, along with `src/outdoors/`. Its only upstream, the community-run overpass-api.de, has timed out or answered 502 since at least 2026-10-19, so the tool mostly returned errors. The public build now has 55 tools (59 with auth). It can be restored from git history if a reliable Overpass instance turns up.

### Added — usage metrics (2026-11-19)
- `serve --sse --metrics-port <PORT>` serves Prometheus metrics at `/metrics` on a separate listener: `slug_mcp_tool_calls_total{tool,outcome}`, `slug_mcp_tool_call_duration_seconds{tool}` and `slug_mcp_sessions_total{client}`. The Docker image passes `--metrics-port 9091`, and `fly.toml` has Fly scrape it privately.
- Every tool call logs one INFO line under `slug_mcp::usage` with the tool, client, outcome and latency. The client name comes from the request's `_meta` for 2026-07-28 stateless calls and from `initialize` for legacy sessions.
- `fly.toml` sets `RUST_LOG = "info,html5ever=error"`, so the dining scrapers' HTML parse warnings no longer fill Fly's log buffer.

### Fixed — cache errors and overwrites (2026-11-19)
- **Every cached tool**: a failed upstream fetch now reports its whole cause chain, so `cache fetch failed: parsing CHP XML` or `cache fetch failed: expected value at line 1 column 1` also says what went wrong underneath. Query strings in URLs are replaced with `?<redacted>`, so the NPS, AirNow and BusTime keys never reach tool output or logs. Each failure is logged once at warn level with its cache key.
- **`get_fire_detections`**: FIRMS puts its MAP_KEY in the URL path, so its request errors no longer carry the URL.
- **Cache overwrites**: writing a key that hasn't expired yet now gives it the new TTL. It used to keep the first write's deadline, so the 5 AM dining menu refresh could expire early.

### Fixed — CHP incident feed (2026-11-19)
- **`get_traffic_incidents` / `get_traffic_summary`**: CHP's server sometimes hands a caller a copy of its feed that is cut off mid-tag and frozen hours in the past, as a 200 (2026-11-19: 180,224 bytes, last modified 11:57 PM the night before). The tool reported "parsing CHP XML", and a complete but frozen copy would have been shown as current. The adapter now rejects cut-off, stale, empty and non-feed answers and says what came back: status, content type, size, Last-Modified and the last characters.
- After a bad copy the tools show the last good list (up to 30 minutes old) under a warning that gives the list's time, and ask CHP nothing for five minutes, because fetching again returned the same copy every time. With no recent list they say that CHP is sending a broken copy and when the next check is. Network errors and non-2xx answers start no pause.
- The footer's "Last updated" on `get_traffic_incidents` is the feed's own Last-Modified time, not the time the answer was formatted.
- **CHP route filter**: `route` on `get_traffic_incidents` and the CHP half of `get_traffic_summary` accepts "SR-17", "Hwy 17", "HWY 17", "Highway 17", "Route 17" and "CA-17", as lane closures already did. It matches whole route numbers, so "1" no longer lists incidents on Hwy 17, US 101 or SR 129, and a query with no number matches nothing.

### Fixed — Streamable HTTP answers for probing clients (2026-11-18)
- A `GET /mcp` that doesn't accept `text/event-stream` (a plain probe, `Accept: */*`) now gets `405 Method Not Allowed` with `Allow: GET, POST, DELETE`, the answer the spec gives a client when the server offers it no stream. rmcp answered `406`. rmcp still answers first, so its Host and Origin checks keep their `403`s.
- Only `/mcp` and `/mcp/` reach rmcp. Paths below it, such as the OAuth discovery probe `/mcp/.well-known/openid-configuration`, now get `404`, which tells a client the server has no auth. rmcp answered `406`.
- Every `/mcp` request is logged once under `slug_mcp::http`: method, path, status, latency, protocol version, Accept, Origin, User-Agent, and whether a session ID was sent. rmcp logs session creation but not its 400/404/406/422 rejections, so a client that failed mid-handshake left no trace. Gemini Apps Developer Mode did exactly that: it initialized a session and never sent `notifications/initialized`, and Fly's metrics showed a `406` among its requests.
- Legacy-session SSE responses (protocol versions before 2026-07-28) no longer start with rmcp's priming event, an empty `data:` with `id: 0` and `retry: 3000` that lets a client resume a dropped stream. Every response here is a single message. Gemini Apps Developer Mode's connector stops right after receiving an `initialize` response that starts with one.

### Added — traffic cameras and bike share (2026-11-13)
- **`get_traffic_cameras`**: Caltrans District 5 cameras in Santa Cruz County (22 on Hwy 1, 4 on Hwy 17), each with a link to its current still image. Out-of-service cameras are listed and flagged. Optional `route` filter.
- **`get_bike_share`**: live Santa Cruz BCycle availability from the public GBFS feed: e-bikes and open docks per station, by station name or nearest to a landmark, station or `lat,lon`, with a `need` filter for a bike or an open dock. UCSC ended its BCycle contract, so once the campus docks leave the feed, campus queries fall back to the nearest city stations.
- Route filters on `get_lane_closures` and `get_traffic_summary` also accept "Highway 17", "Route 17" and "CA-1".
- The public build now has 56 tools (60 with auth).

### Fixed — upstream drift (2026-11-12)
- **`get_air_quality`**: AirNow retired its ZIP-code, lat/long and forecast web services on 2026-10-01, so every call returned 410 Gone. The ZIP is now geocoded through Open-Meteo (cached a day) and observations come from the bounding-box data service (`/aq/data/?BBOX=…`). Each pollutant reports the nearest monitor inside `distance_miles` from the last three hours, with the site name and distance, in the ZIP's local time.
- **`get_beach_water_quality`**: the BeachWatch republish renamed `30DayGeoMean` to `GeoMean_30Day`, and the query failed with 409. The tool reads the new column and adds the new `Count_30Day` and `GeoMean_6Week` columns. It now filters on the Santa Cruz County project, because the `O%` station-code filter also matched Orange, San Diego, San Luis Obispo and San Francisco beaches. A CKAN error envelope on a non-2xx response is reported with its Postgres message, for example `column "30DayGeoMean" does not exist`.
- **`get_group_exercise_classes`**: the tool scrapes the goslugs.com hub page, which always shows the current term. It reads the term from the hub's one unlinked label, so it no longer serves the pinned Spring 2026 schedule. Cells that stack two classes now give one entry each (Fall 2026: 40 classes, up from 27, and each class has its own room). An empty program link in front of the real one no longer drops the class.
- **`get_upcoming_events` / `search_events`**: Tribe titles, venues, organizers, categories, tags and costs are decoded from HTML (`&#8211;` → –, `&amp;` → &). Descriptions are converted the same way, so entities no longer reach the model.
- **`get_upcoming_events` / `search_events`** no longer list events that already ended. Tribe's default window is the whole current day, so by evening the list led with that morning's events. Upcoming events now query `starts_after` the current Pacific time; searches query `ends_after`, so an exhibit that is still running stays in the results.

### Changed — MCP 2026-07-28 conformance (2026-10-19)
- **rmcp 3.2 → 3.5.1**: `tools/list` now carries the `ttlMs` / `cacheScope` hints that 2026-07-28 makes required, and explicit-port entries in the Origin allow-list match origins that omit the default port. `get_info` returns `ServerConfig`; the `ServerInfo` alias is deprecated.
- **Tool titles and annotations**: every tool has a display `title` and explicit hints. The 54 public tools are `readOnlyHint: true, openWorldHint: true`. Of the auth tools, `login` (opens a browser, saves a session file) and `authenticate` (stores a token for the connection) are marked as changing state, `check_auth` as read-only and local, and `get_meal_balance` as read-only and open-world.
- **Server identity**: `serverInfo` adds the title "Slug MCP", a description and the repository URL.
- **`tools/list` cache hints**: 2026-07-28 clients are told the list is fresh for 24 hours and may be cached publicly. rmcp's fallback is `ttlMs: 0, private`. Older protocol versions get no hint fields.
- **Streamable HTTP hardening**: Origin validation is enforced, as the spec requires. A request whose `Origin` isn't on the allow-list gets 403. Requests without an `Origin` header still pass, which covers Claude Code, Claude Desktop and ChatGPT's backend. The default list is the loopback origins (`http://localhost:*`, `http://127.0.0.1:*`, `http://[::1]:*`), so MCP Inspector keeps working; `SLUG_MCP_ALLOWED_ORIGINS` (comma-separated, scheme required, `:*` for any port) replaces it. Request bodies are capped at 64 KiB (413 above; rmcp's default was 4 MiB). Stateless 2026-07-28 requests get plain JSON replies instead of one-event SSE streams.
- **Tests** (`tests/mcp_protocol.rs`): every tool's title and hints, and that only the auth tools change state; `serverInfo` identity; a hand-built 2026-07-28 `tools/list` returns JSON with the 24-hour public hints while a legacy session gets none; cross-site and `null` origins get 403 while loopback and absent origins pass; a body over 64 KiB gets 413.

### Changed — hosting moved to Fly.io (2026-09-25)
- The public server moved from the retired UCSC ITS VM (`2262-cse115b-02.be.ucsc.edu`) to Fly.io at **`https://slug-mcp.fly.dev/mcp`**. Existing connectors need re-adding with the new URL.
- **`serve --host`** sets the SSE bind address (default `127.0.0.1`; the container passes `0.0.0.0`).
- `SLUG_MCP_ALLOWED_HOSTS` no longer defaults to including the VM hostname; unset, only loopback Host headers are accepted.
- Added `Dockerfile`, `fly.toml`, and a GitHub Actions deploy on pushes to the `deploy/flyio` branch; removed `deploy.sh` and `.gitlab-ci.yml`.
- The image bundles the InCommon ECC intermediate that `nutrition.sa.ucsc.edu` fails to send, so dining menus load from Linux.
- **`search_eventbrite_events`** fails with the upstream status when Eventbrite refuses the discover page, instead of reporting "No Eventbrite events found". Eventbrite's CDN serves Fly's IPs a 405 CAPTCHA page, so the hosted server can't reach it.

### Fixed — live tool check follow-ups (2026-09-04)
- **`search_classes`**: the instructor filter posted `binds[:instr_name]`, but PISA reads `binds[:instructor]` — every instructor query silently returned no results.
- **eBird species lookups**: the taxonomy index asked for all ~1050 California species codes in one `species=` value (~7.5 KB), which eBird answers 400; codes are now fetched in batches. Fixes `find_nearest_bird_sighting` and species-filtered `search_bird_observations`.
- **`search_events`**: the category is checked against the events API's own slug catalog (cached 6 h; a failed catalog fetch doesn't block the search) instead of forwarding an unknown slug and surfacing the upstream 400. The parameter description no longer suggests `"lecture"`, which is not a valid slug.
- **Invalid-argument failures** (`search_events`, `search_outdoors`) are returned as tool-level errors (`isError: true`) instead of `-32603`, which most MCP clients render opaquely — the list of valid values now actually reaches the caller.
- **`get_nutrition_info`**: an unknown recipe id returns a not-found message instead of a well-formed label with an empty title and every nutrient `N/A`.
- **`get_tides`**: non-default stations are named from NOAA's station metadata, degrading to the bare id — `San Francisco, CA (9414290)` rather than `station 9414290 (9414290)`.
- **`get_sc_wharf_state`**: sample age renders as `18 days ago` instead of `latency 25998m`.

### Changed — dependencies (2026-09-03)
- **rmcp 2.1 → 3.2**: `call_tool` returns `CallToolResponse`; `ListToolsResult` gains cache-hint fields; `StreamableHttpServerConfig::stateful_mode` is now `legacy_session_mode`.
- **aes-gcm 0.10 → 0.11 / sha2 0.10 → 0.11** (RustCrypto hybrid-array line): session nonce via `aead::Generate`, digest returned directly as the AES key.
- **base64 0.22 → 0.23, quick-xml 0.41 → 0.42**, plus all semver-compatible updates (tokio 1.53, clap 4.6.6, regex 1.13, moka 0.12.16, schemars 1.2.2, …).

### Fixed — tool audit (2026-09-03)
- **Transit**: stop search folds `&`/"and", accepts a majority of query tokens, and resolves hub aliases ("Metro Center" → Pacific & Center, "Main Entrance" → Bay & High); BusTime is now the primary prediction source (its stop ids match the catalog; GTFS-RT trip_updates uses a different id namespace) with a 30 s cache and occupancy joined from the GTFS-RT vehicles feed; system alerts are filtered by `active_period` with an Upcoming section; per-route alert bulletins are cached as data (errors are never cached); a partially failed stops fan-out is no longer cached for a day; unassigned buses render as "Not in service"; `get_route_delays` explains that SC Metro publishes no delay values.
- **Dining**: the upstream `Mo 1:00-13:00` placeholder is dropped at parse time; dated ranges that carry opens/closes are hours, not closures; `M/D/YYYY` menu dates normalize to ISO (closure detection and cache keys agree); multi-day closures are always kept in "Upcoming Special Hours".
- **Events**: all-day Tribe events render as dates (a DST-shifted `00:59:59` end no longer spills to the next day).
- **Recreation**: group-exercise term label derives from the scraped page's URL (description no longer hardcodes a term); facility schedules render the open windows implied by "Facility Closed" blocks; `BYSETPOS=-1` (last weekday of month) expands correctly; schedule cache key includes the date.
- **Ocean**: SC Wharf falls back to the newest available sample (`orderByMax`) with a STALE banner when the ERDDAP dataset lags; the research-snapshot checksum now hashes a source manifest (a missing source can't collide with a complete snapshot) and reports `sources_present`; ERDDAP no-data answers are a typed error; oversized responses are rejected by `Content-Length` before buffering.
- **Buoys / climbing / air / sky**: wave-buoy defaults drop the dead 46114 feed for 46239 (Point Sur); climbing area search ranks exact-name and California matches first; AirNow observations are labelled PDT/PST correctly; tide, twilight, and Open-Meteo caches roll over at midnight; twilight is requested for the Pacific date instead of the UTC date.
- **Robustness**: NWS alert outages are reported as unavailable rather than "0 alerts"; USGS earthquake windows are computed in UTC; empty classroom/summer-calendar scrapes are never cached; PISA/LibCal/directory fetches check HTTP status; library dates are validated; half-specified bird-search coordinates are rejected; SWPC total failures are not cached; Overpass fetches a generous set so nearest-first is real; class-search page offsets are bounded.

### Added

#### Environmental & Recreational Tools
- **`get_sun_moon`** — sunrise/sunset, civil/nautical/astronomical twilight, moon phase, and UV index for Santa Cruz or custom coordinates (Open-Meteo + sunrise-sunset.org).
- **`get_space_weather`** — current Kp index, NOAA G/R/S storm scales, and solar wind summary from NOAA SWPC. No auth.
- **`search_outdoors`** — OpenStreetMap features near a location via Overpass API: trails, peaks, viewpoints, water/restrooms, parking. No auth. Cross-references `get_national_park_info` for NPS units.
- **`search_climbing_routes`** — OpenBeta GraphQL climbing route database. Best coverage for Pinnacles National Park (319 routes) and Santa Cruz bouldering (39 routes); Castle Rock not yet indexed upstream.
- **`get_earthquakes`** — recent USGS seismic events near Santa Cruz (default 50 km radius, M1.0+, last 7 days). Magnitude, depth, location, felt reports, tsunami flags.
- **`get_beach_water_quality`** — California BeachWatch bacteria monitoring (Enterococcus, Total/Fecal Coliform, E. coli) with AB411 threshold assessments for 24+ Santa Cruz County beaches. data.ca.gov CKAN, no auth.
- **`get_national_park_info`** — NPS Developer API: hours, fees, activities, directions, weather, contacts. Authoritative source for NPS units. Requires free `NPS_API_KEY` (graceful-disable with registration link).
- **`get_air_quality_forecast`** — Open-Meteo hourly PM2.5/PM10/AQI forecast (1–5 days) plus pollen forecasts (grass, birch, alder, ragweed, olive, mugwort). No auth. Complements the regulatory-monitor `get_air_quality` (AirNow).

#### Field Research Tools
- **`get_tides`** — NOAA CO-OPS high/low tide predictions for any coastal station (default 9413450 Monterey). Heights in feet above MLLW, grouped by date, up to 7 days.
- **`get_buoy_observations`** — NDBC realtime2 text feed renderer: latest wind, significant wave height/period, air + water temperature, pressure, and a ~3h water-temp trend. Default station 46042 (Monterey Bay).
- **`get_wave_buoy`** — CDIP/NDBC `.spec` swell vs wind-wave breakdown (height, period, direction, steepness) across Monterey-area waveriders (default 46114 Pt. Sur, 46236 Monterey Canyon, 46042 Monterey).
- **`get_stream_conditions`** — USGS NWIS Instantaneous Values API for discharge (cfs), gage height (ft), and water temperature. Default gauge 11160500 (San Lorenzo River at Big Trees). Overridable parameter codes.
- **`search_species_observations`** — iNaturalist v1 API (no auth) for recent species observations near Santa Cruz. Filters by free-text query, iconic taxon, days back, custom lat/lon.
- **`search_bird_observations`** — eBird API 2.0 recent observations near Santa Cruz. Requires `EBIRD_API_KEY` (graceful-disable with registration link).
- **`get_air_quality`** — EPA AirNow current AQI by ZIP code (default 95064 UCSC) with one row per pollutant. Requires `AIRNOW_API_KEY` (graceful-disable).
- Shared `degrees_to_compass` helper moved to `src/util.rs` so tides/buoy/wave_buoy/marine all format direction labels consistently.

#### Campus Service Modules
- **Eventbrite event search** — search community events, concerts, meetups, and workshops near Santa Cruz (25-mile radius) via Eventbrite scraper. Returns event details with direct registration links.
- **Recreation facility occupancy** — live headcounts for UCSC gym, pool, fields, climbing wall, and wellness center from `campusrec.ucsc.edu`. Includes facility schedule lookup.
- **Library study room availability** — room-by-room time slot availability for McHenry Library and Science & Engineering Library via LibCal. Includes authenticated room booking through UCSC Shibboleth SSO.
- **Class search** — search the UCSC class schedule via PISA (`pisa.ucsc.edu`). Filter by subject, course number, instructor, title, GE requirement. Returns enrollment counts, meeting times, locations, and instruction mode.
- **Campus directory** — look up UCSC faculty, staff, and graduate student contact info, office locations, and department affiliations.
- **Classroom directory** — search general-assignment classrooms by capacity, building, seating style, AV equipment, and physical features.
- **Shared HTML utility module** (`src/util.rs`) — reusable `clean_html` and `extract_text` helpers for scraper modules.

#### Multi-User Auth (SSE Deployment)
- **`slug-mcp export-token`** CLI subcommand — runs browser login locally (CruzID + Duo MFA), prints a portable base64 auth token to stdout.
- **`authenticate` MCP tool** — accepts a token from `export-token` and stores it as per-session auth state on the SSE server. Each connected client gets independent credentials.
- **`slug-mcp serve`** subcommand — explicit entry point for stdio/SSE mode (bare `slug-mcp` still defaults to stdio for backward compatibility).

### Changed
- **`get_air_quality` and `get_air_quality_forecast` tool descriptions** — clarified when to prefer each (regulatory measured vs modeled forecast/no-key) so the LLM picks correctly.
- **`search_outdoors` and `get_national_park_info` tool descriptions** — added mutual cross-references for NPS units vs everything-else.
- **Split `src/nps/mod.rs`** into `mod.rs` (service + request type) and `scraper.rs` (API client + JSON types + formatters), matching the existing `recreation/`, `library/`, `dining/` pattern.
- **Parallelized dining and library fetches** — dining menu and library availability scraping now use `futures_util::future::join_all` for concurrent requests instead of sequential loops.
- **Improved event tool descriptions** — campus event and Eventbrite tools now cross-reference each other so LLMs call both for complete event coverage.
- **Server instructions** updated to guide LLMs to pair campus + Eventbrite event tools together.
- Scrapers refactored to use shared `util.rs` helpers, reducing HTML-handling duplication across modules.
- Auth-dependent tools (`get_meal_balance`, `book_study_room`) now check both per-session token (SSE) and disk session (stdio), with updated help messages mentioning both `login` and `authenticate`.
- `check_auth` reports token-based auth separately from disk-based auth.
- Replaced legacy CAS module with CDP-based browser automation supporting full Shibboleth + Duo MFA flow.

### Removed
- **Study-room booking** — removed the `book_study_room` tool and the entire LibCal checkout protocol (`book_room`, slot-claim/hold, patron-form parsing). LibCal finalizes patron checkout with a JavaScript token→session exchange that a non-JS HTTP client can't complete, so booking couldn't reliably succeed over the wire. Study-room **availability** (`get_study_room_availability`) is unaffected.
- **SlugLoop campus loop bus module** — removed `src/slugloop/` (api.rs, mod.rs, stops.rs) and associated tool handlers (`get_loop_bus_locations`, `get_loop_bus_eta`). The SlugLoop API was decommissioned (site converted to React SPA with Firebase backend, no public REST endpoints). SC Metro BusTime API remains available for metro bus tracking.

## [0.1.0] — 2026-03-19

### Added
- Initial MCP server with stdio + SSE (Streamable HTTP) transports.
- **Dining menus** — scrapes `nutrition.sa.ucsc.edu` for all 5 dining halls with dietary tags (vegetarian, vegan, halal, gluten-free, allergens).
- **Nutrition facts** — per-item nutrition label lookup by recipe ID.
- **Dining hours** — location hours from `din.dining.ucsc.edu` with schema.org microdata parsing.
- **Meal plan balance** — authenticated scrape of Slug Points / Banana Bucks from GET/CBORD via SAML.
- **Campus events** — search and list upcoming events from `events.ucsc.edu` Tribe Events REST API.
- **UCSC SSO login** — browser-based Shibboleth authentication with encrypted session persistence (AES-256-GCM, 8-hour TTL).
- Moka in-memory cache with per-resource TTLs.
