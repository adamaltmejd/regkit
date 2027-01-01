//! The catalog's MCP tools ([`Catalog`], which the `order` subcommand also calls), and
//! `fetch`: save the catalog answers `compile` reads (DESIGN.md, "Fetch"). The crate's
//! only network use: it sends the project document and reads metadata answers. `compile`
//! and `generate` stay offline.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use reg_core::issue::Period;
use reg_core::manifest::Manifest;
use reg_core::project::ProjectData;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};
use ureq::http::Uri;

use crate::Refusal;
use crate::compile::{
    Answers, FETCHED_PROJECT, Order, check_periods, load_answers, one_year_delivery, years,
};
use crate::input::{
    ClassificationCodes, Envelope, LogicalOrder, Resolved, SegmentPage, ValuesPage, check_api,
};
use crate::order_table::{self, Previous, Row};

/// Which order answer to save: the logical order (any catalog) as `order.json`, or a
/// steward's order file, with the delivery's own names, as `manifest.json`.
#[derive(Clone, Copy)]
pub enum Mode {
    Order,
    Materialize,
}

impl Mode {
    fn file(self) -> &'static str {
        match self {
            Self::Order => "order.json",
            Self::Materialize => "manifest.json",
        }
    }

    fn operation(self) -> &'static str {
        match self {
            Self::Order => "order",
            Self::Materialize => "materialize_order",
        }
    }
}

/// `segments` takes up to this many variables, and every listing up to this many items
/// a page.
const BATCH: usize = 200;
/// The hosted rate limit answers 429 with `Retry-After` (200 calls, then one a second),
/// so a call rarely waits more than once.
const ATTEMPTS: u32 = 30;
const MAX_ANSWER_BYTES: u64 = 256 * 1024 * 1024;

/// A steward's credential, sent only to the one steward host it was issued for: a
/// Cloudflare Access service token, or the site's shared password. No `Debug` or
/// `Display`: the secret must reach nothing but the request headers.
enum Credential {
    Access { id: String, secret: String },
    Password(String),
}

/// One host's table in the credentials file.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct HostCredential {
    password: Option<String>,
    cf_access_client_id: Option<String>,
    cf_access_client_secret: Option<String>,
}

impl Credential {
    const ID: &'static str = "CF_ACCESS_CLIENT_ID";
    const SECRET: &'static str = "CF_ACCESS_CLIENT_SECRET";
    const PASSWORD: &'static str = "STEWARD_PASSWORD";
    const HOST: &'static str = "STEWARD_HOST";

    /// The credential from the environment (variables, not flags, so the secret stays
    /// out of shell history), for the catalog at `url`: the Access pair
    /// `CF_ACCESS_CLIENT_ID` and `CF_ACCESS_CLIENT_SECRET`, or `STEWARD_PASSWORD`.
    /// `None` when none is set, or when `url`'s host is not the one named by
    /// `STEWARD_HOST`: a credential exported for one steward never goes to another host.
    ///
    /// # Errors
    ///
    /// `access_credentials` when only one of the pair is set, both kinds are set, a value
    /// is not a valid header value, or the credential would go to `url` over plain http
    /// (anything but a loopback host) or with user-info in the URL. The error names the
    /// variable, never its value.
    fn from_env(url: &str) -> Result<Option<Self>, Refusal> {
        if let Some(credential) = Self::from_vars(url, |name| std::env::var(name).ok())? {
            return Ok(Some(credential));
        }
        Self::from_file(
            url,
            std::env::var("XDG_CONFIG_HOME").ok(),
            std::env::var("HOME").ok(),
        )
    }

    /// The credential from the per-host file `<config>/regkit/credentials`
    /// (`$XDG_CONFIG_HOME`, else `$HOME/.config`): a TOML table per steward host,
    /// `["steward.example"]`, holding `password`, or `cf_access_client_id` and
    /// `cf_access_client_secret`. `None` when there is no file or no table for `url`'s
    /// host. The table's name plays the part of `STEWARD_HOST`, so the same checks apply.
    ///
    /// # Errors
    ///
    /// `access_credentials` when the file is readable by anyone but its owner (Unix),
    /// is not a table per host with those keys, or holds a credential
    /// `from_vars` refuses. The error names the file, never its contents.
    fn from_file(
        url: &str,
        xdg: Option<String>,
        home: Option<String>,
    ) -> Result<Option<Self>, Refusal> {
        let refuse = |message: String| Refusal::new("access_credentials", url, message);
        let Some(dir) = xdg
            .filter(|d| !d.is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                home.filter(|h| !h.is_empty())
                    .map(|h| Path::new(&h).join(".config"))
            })
        else {
            return Ok(None);
        };
        let path = dir.join("regkit").join("credentials");
        let shown = path.display();
        let mut file = match std::fs::File::open(&path) {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(refuse(format!("cannot read {shown}: {}", e.kind()))),
        };
        // The mode is checked on the open handle, before a byte is read.
        // simplify: Unix only; add an ACL check if Windows researchers keep stewards'
        // secrets here.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = file
                .metadata()
                .map_err(|e| refuse(format!("cannot read {shown}: {}", e.kind())))?
                .permissions()
                .mode();
            if mode & 0o077 != 0 {
                return Err(refuse(format!(
                    "{shown} is readable by others (mode {:o}): run chmod 600 on it",
                    mode & 0o777
                )));
            }
        }
        let mut text = String::new();
        std::io::Read::read_to_string(&mut file, &mut text)
            .map_err(|e| refuse(format!("cannot read {shown}: {}", e.kind())))?;
        let hosts: BTreeMap<String, HostCredential> = toml::from_str(&text).map_err(|e| {
            // The parser's message quotes the offending text, which may be a secret.
            let line = e.span().map_or(0, |s| text[..s.start].matches('\n').count() + 1);
            refuse(format!(
                "{shown} is not a table per host with password, or cf_access_client_id and cf_access_client_secret (line {line})"
            ))
        })?;
        let host = url
            .parse::<Uri>()
            .ok()
            .and_then(|u| u.host().map(str::to_owned))
            .unwrap_or_default();
        let Some((name, entry)) = hosts.iter().find(|(h, _)| h.eq_ignore_ascii_case(&host)) else {
            return Ok(None);
        };
        Self::from_vars(url, |var| match var {
            Self::ID => entry.cf_access_client_id.clone(),
            Self::SECRET => entry.cf_access_client_secret.clone(),
            Self::PASSWORD => entry.password.clone(),
            Self::HOST => Some(name.clone()),
            _ => None,
        })
        .map_err(|mut r| {
            r.message = format!("in {shown}, table \"{name}\": {}", r.message);
            r
        })
    }

    fn from_vars(url: &str, var: impl Fn(&str) -> Option<String>) -> Result<Option<Self>, Refusal> {
        let refuse = |message: String| Refusal::new("access_credentials", url, message);
        let credential = match (var(Self::ID), var(Self::SECRET), var(Self::PASSWORD)) {
            (None, None, None) => return Ok(None),
            (Some(id), Some(secret), None) => Self::Access { id, secret },
            (None, None, Some(password)) => Self::Password(password),
            (_, _, Some(_)) => {
                return Err(refuse(format!(
                    "set {} or the pair {} and {}, not both",
                    Self::PASSWORD,
                    Self::ID,
                    Self::SECRET
                )));
            }
            _ => {
                return Err(refuse(format!(
                    "set both {} and {}, or neither",
                    Self::ID,
                    Self::SECRET
                )));
            }
        };
        for (name, value) in credential.values() {
            if value.is_empty() || !value.bytes().all(|b| (0x21..=0x7e).contains(&b)) {
                return Err(refuse(format!(
                    "{name} is empty or has characters a header cannot carry"
                )));
            }
        }
        let uri: Uri = url
            .parse()
            .map_err(|_| refuse("the catalog URL is not a valid URL".to_owned()))?;
        let host = uri.host().unwrap_or_default();
        if !var(Self::HOST).is_some_and(|h| h.eq_ignore_ascii_case(host)) {
            return Ok(None);
        }
        let https = uri.scheme_str() == Some("https");
        if !https && !is_loopback(host) {
            return Err(refuse(
                "the catalog URL must be https when a steward credential is sent".to_owned(),
            ));
        }
        if uri.authority().is_some_and(|a| a.as_str().contains('@')) {
            return Err(refuse(
                "the catalog URL must not carry user-info".to_owned(),
            ));
        }
        Ok(Some(credential))
    }

    /// Each secret value with the variable it came from.
    fn values(&self) -> Vec<(&'static str, &str)> {
        match self {
            Self::Access { id, secret } => vec![(Self::ID, id), (Self::SECRET, secret)],
            Self::Password(password) => vec![(Self::PASSWORD, password)],
        }
    }

    /// The request headers that carry the credential.
    fn headers(&self) -> Vec<(&'static str, String)> {
        match self {
            Self::Access { id, secret } => vec![
                ("CF-Access-Client-Id", id.clone()),
                ("CF-Access-Client-Secret", secret.clone()),
            ],
            Self::Password(password) => vec![("Authorization", format!("Bearer {password}"))],
        }
    }

    /// `text` with the credential removed, raw and as JSON-escaped, so no diagnostic
    /// echoed back by an endpoint can print it.
    fn redact(&self, text: &str) -> String {
        let mut text = text.to_owned();
        for (_, value) in self.values() {
            let escaped = Value::from(value).to_string();
            text = text
                .replace(&escaped[1..escaped.len() - 1], "[redacted]")
                .replace(value, "[redacted]");
        }
        text
    }

    /// Every refusal with the credential removed from its location and message.
    fn redacted(&self, refusals: &[Refusal]) -> Vec<Refusal> {
        refusals
            .iter()
            .map(|r| Refusal::new(r.code, self.redact(&r.at), self.redact(&r.message)))
            .collect()
    }
}

fn is_loopback(host: &str) -> bool {
    matches!(host, "127.0.0.1" | "localhost" | "[::1]")
}

/// A catalog's MCP endpoint.
pub struct Catalog {
    agent: ureq::Agent,
    /// The MCP endpoint, `<origin>/mcp`.
    url: String,
    origin: String,
    credential: Option<Credential>,
    calls: Cell<u32>,
    waited: Cell<Duration>,
}

impl Catalog {
    /// A catalog at `url`, with the steward credential from the environment when it
    /// applies to that URL (`Credential::from_env`).
    ///
    /// # Errors
    ///
    /// `catalog_unreadable` for a URL that does not end in `/mcp`; `access_credentials`, as
    /// `Credential::from_env`.
    pub fn from_env(url: &str) -> Result<Self, Refusal> {
        let Some(origin) = url.trim_end_matches('/').strip_suffix("/mcp") else {
            return Err(Refusal::new(
                "catalog_unreadable",
                url,
                "the catalog URL must end in /mcp, e.g. https://regkit.se/mcp",
            ));
        };
        // Resolved from the same `url` the calls go to, so it cannot be paired with another.
        let credential = Credential::from_env(url)?;
        // No redirects: Access answers a call without a valid token by redirecting to its
        // login page, and a credential must not follow a redirect to another host. A loopback
        // catalog is reached directly, never through a proxy from the environment.
        let loopback = url
            .parse::<Uri>()
            .is_ok_and(|u| u.host().is_some_and(is_loopback));
        let agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(0)
            .proxy(if loopback {
                None
            } else {
                ureq::Proxy::try_from_env()
            })
            .timeout_global(Some(Duration::from_secs(300)))
            .build()
            .into();
        Ok(Self {
            agent,
            url: url.to_owned(),
            origin: origin.to_owned(),
            credential,
            calls: Cell::new(0),
            waited: Cell::new(Duration::ZERO),
        })
    }

    /// The tool calls made so far, a retried one once.
    pub fn calls(&self) -> u32 {
        self.calls.get()
    }

    /// The time slept so far because the rate limit refused a call (429).
    pub fn rate_limit_wait(&self) -> Duration {
        self.waited.get()
    }

    /// One `tools/call`: its `structuredContent`, the document the HTTP API returns.
    /// Retried as `Catalog::exchange` states.
    ///
    /// # Errors
    ///
    /// `network` for a failed request; `catalog_unreadable` for a reply that is not a
    /// tool result; `catalog_refused` for the catalog's error, then one per finding.
    pub fn call(&self, tool: &str, arguments: &Value) -> Result<Value, Vec<Refusal>> {
        self.call_unredacted(tool, arguments)
            .map_err(|r| self.redacted(r))
    }

    /// `text` with the credential removed; redact the whole text before cutting it short, so
    /// a value straddling the cut cannot leave its prefix.
    fn redact(&self, text: &str) -> String {
        self.credential
            .as_ref()
            .map_or_else(|| text.to_owned(), |c| c.redact(text))
    }

    fn redacted(&self, refusals: Vec<Refusal>) -> Vec<Refusal> {
        match &self.credential {
            Some(credential) => credential.redacted(&refusals),
            None => refusals,
        }
    }

    fn call_unredacted(&self, tool: &str, arguments: &Value) -> Result<Value, Vec<Refusal>> {
        let body = json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": tool, "arguments": arguments },
        })
        .to_string();
        let (status, text, evidence) = self.exchange(&self.url, || {
            let mut request = self
                .agent
                .post(&self.url)
                .header("content-type", "application/json")
                .header("accept", "application/json, text/event-stream");
            for (name, value) in self.credential.iter().flat_map(Credential::headers) {
                request = request.header(name, value);
            }
            request.send(&body)
        })?;
        let at = format!("{}: {tool}", self.url);
        let reply: Value = serde_json::from_str(&text)
            .map_err(|_| vec![self.not_json(&at, status, evidence, &text, "a JSON-RPC reply")])?;
        if let Some(error) = reply.get("error") {
            return Err(vec![Refusal::new(
                "catalog_unreadable",
                &at,
                format!("HTTP {status}, JSON-RPC error: {error}"),
            )]);
        }
        let result = &reply["result"];
        let document = result.get("structuredContent").cloned();
        match (result["isError"].as_bool(), document) {
            (Some(false), Some(document)) => Ok(document),
            (Some(true), Some(document)) => Err(catalog_refusals(&at, &document)),
            _ => Err(vec![Refusal::new(
                "catalog_unreadable",
                &at,
                format!(
                    "HTTP {status}, not a tool result: {}",
                    self.redact(&reply.to_string())
                        .chars()
                        .take(300)
                        .collect::<String>()
                ),
            )]),
        }
    }

    /// A classification version's whole code list: `GET /api/codes/{ref}` beside the MCP
    /// endpoint, since no tool sends one (#2675). Retried as [`Catalog::call`] is.
    ///
    /// # Errors
    ///
    /// As [`Catalog::call`].
    pub fn codes(&self, version: &str) -> Result<Value, Vec<Refusal>> {
        self.codes_unredacted(version).map_err(|r| self.redacted(r))
    }

    fn codes_unredacted(&self, version: &str) -> Result<Value, Vec<Refusal>> {
        let url = format!("{}/api/codes/{version}", self.origin);
        let (status, text, evidence) = self.exchange(&url, || {
            let mut request = self.agent.get(&url);
            for (name, value) in self.credential.iter().flat_map(Credential::headers) {
                request = request.header(name, value);
            }
            request.call()
        })?;
        let document: Value = serde_json::from_str(&text)
            .map_err(|_| vec![self.not_json(&url, status, evidence, &text, "a catalog answer")])?;
        match status {
            200 => Ok(document),
            _ if document["error"].is_object() => Err(catalog_refusals(&url, &document)),
            _ => Err(vec![Refusal::new(
                "catalog_unreadable",
                &url,
                format!("HTTP {status}, not a catalog answer"),
            )]),
        }
    }

    /// One request to `url`: its status, its body and whether it is a sign-in refusal.
    /// Retries a 408, 429 or 5xx gateway reply, as `curl --retry` did, after its
    /// `Retry-After` (one second without one).
    fn exchange(
        &self,
        url: &str,
        send: impl Fn() -> Result<ureq::http::Response<ureq::Body>, ureq::Error>,
    ) -> Result<(u16, String, Option<SignIn>), Vec<Refusal>> {
        let network = |e: ureq::Error| {
            vec![Refusal::new(
                "network",
                url,
                format!("could not reach the catalog at {url}: {e}"),
            )]
        };
        let mut attempt = 1;
        self.calls.set(self.calls.get() + 1);
        loop {
            let mut response = send().map_err(network)?;
            let status = response.status().as_u16();
            let evidence = access_evidence(&response, status, self.credential.is_some());
            if matches!(status, 408 | 429 | 500 | 502 | 503 | 504) && attempt < ATTEMPTS {
                let wait = response
                    .headers()
                    .get("retry-after")
                    .and_then(|v| v.to_str().ok()?.trim().parse().ok())
                    .unwrap_or(1u64);
                let wait = Duration::from_secs(wait.min(60));
                std::thread::sleep(wait);
                if status == 429 {
                    self.waited.set(self.waited.get() + wait);
                }
                attempt += 1;
                continue;
            }
            let text = response
                .body_mut()
                .with_config()
                .limit(MAX_ANSWER_BYTES)
                .read_to_string()
                .map_err(network)?;
            return Ok((status, text, evidence));
        }
    }

    /// The refusal for a reply that is not `expected`, or not JSON at all.
    fn not_json(
        &self,
        at: &str,
        status: u16,
        evidence: Option<SignIn>,
        text: &str,
        expected: &str,
    ) -> Refusal {
        if let Some(sign_in) = evidence {
            return self.access_refusal(at, status, sign_in);
        }
        let start: String = self.redact(text).chars().take(300).collect();
        Refusal::new(
            "catalog_unreadable",
            at,
            if start.is_empty() {
                format!("HTTP {status}, an empty reply and not {expected}")
            } else {
                format!("HTTP {status}, not {expected}: {start}")
            },
        )
    }

    /// The reply is a sign-in refusal, not JSON: the steward is behind Cloudflare Access
    /// or a password and did not accept the call.
    fn access_refusal(&self, at: &str, status: u16, sign_in: SignIn) -> Refusal {
        let advice = match (&self.credential, sign_in) {
            (Some(Credential::Access { .. }), SignIn::Access) => {
                "the token was not accepted: check that it is a service token with a policy for this steward and has not expired"
            }
            (Some(Credential::Password(_)), SignIn::Password) => {
                "the password was not accepted: check STEWARD_PASSWORD, or password in ~/.config/regkit/credentials, with the steward"
            }
            (Some(_), SignIn::Password) => {
                "the steward asks for a password, not an Access token: set STEWARD_PASSWORD (or password in ~/.config/regkit/credentials) instead of the Access token"
            }
            (Some(_), SignIn::Access) => {
                "the steward is behind Cloudflare Access, not a password: set CF_ACCESS_CLIENT_ID and CF_ACCESS_CLIENT_SECRET to a service token (or cf_access_client_id and cf_access_client_secret in ~/.config/regkit/credentials) instead of the password"
            }
            (None, SignIn::Password) => {
                "the steward asks for a password: set STEWARD_PASSWORD and STEWARD_HOST, or put password under the host's table in ~/.config/regkit/credentials (the password is sent to no other host)"
            }
            (None, SignIn::Access) => {
                "the steward is behind Cloudflare Access: set CF_ACCESS_CLIENT_ID, CF_ACCESS_CLIENT_SECRET and STEWARD_HOST, or put cf_access_client_id and cf_access_client_secret under the host's table in ~/.config/regkit/credentials (the token is sent to no other host)"
            }
        };
        Refusal::new(
            "access_required",
            at,
            format!("HTTP {status}, a sign-in refusal instead of JSON: {advice}"),
        )
    }
}

/// Which sign-in refused a call.
#[derive(Clone, Copy)]
enum SignIn {
    Access,
    Password,
}

/// Whether a non-JSON reply is a sign-in refusal, and whose: from Cloudflare Access, a
/// redirect to its login domain, a `cf-access-*` response header, or a 403 to a
/// credentialed request; from a password-protected steward, a 401 with
/// `www-authenticate`.
fn access_evidence(
    response: &ureq::http::Response<ureq::Body>,
    status: u16,
    credentialed: bool,
) -> Option<SignIn> {
    let login = response
        .headers()
        .get("location")
        .and_then(|v| v.to_str().ok()?.parse::<Uri>().ok())
        .is_some_and(|u| {
            u.host()
                .is_some_and(|h| h.ends_with(".cloudflareaccess.com"))
        });
    let header = response
        .headers()
        .keys()
        .any(|k| k.as_str().starts_with("cf-access-"));
    if login || header || (status == 403 && credentialed) {
        Some(SignIn::Access)
    } else if status == 401 && response.headers().contains_key("www-authenticate") {
        Some(SignIn::Password)
    } else {
        None
    }
}

/// The catalog's error document as refusals: its code, message and remediation, then one
/// per item of its `issues` (`project_invalid`) or `findings` (`order_blocked`), errors
/// first, each with its level and code and located by its path.
fn catalog_refusals(at: &str, document: &Value) -> Vec<Refusal> {
    let error = &document["error"];
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let mut refusals = vec![Refusal::new(
        "catalog_refused",
        at,
        format!(
            "{}: {} {}",
            text(&error["code"]),
            text(&error["message"]),
            text(&error["remediation"])
        ),
    )];
    let fields = &error["fields"];
    let mut findings: Vec<&Value> = ["issues", "findings"]
        .into_iter()
        .filter_map(|key| fields[key].as_array())
        .flatten()
        .collect();
    findings.sort_by_key(|f| f["level"] != "error");
    refusals.extend(findings.into_iter().map(|f| {
        Refusal::new(
            "catalog_refused",
            text(&f["path"]),
            format!(
                "{} {}: {}",
                text(&f["level"]),
                text(&f["code"]),
                text(&f["message"])
            ),
        )
    }));
    refusals
}

/// What a fetch saved: the answers, and how many of them it kept from the fetch before.
pub struct Fetched {
    pub answers: usize,
    pub kept: usize,
    /// The changes written to `order_changes.txt`; `None` when there was no earlier order
    /// to compare with.
    pub changes: Option<usize>,
}

/// Save every answer `compile` reads into `out`: the order answer, every page of
/// `segments` per table (its variables in batches) and per variable without a binding
/// (a row key may be another register's), each over the years `compile` reads there, every
/// page of each value set those segments use, the whole code list of each classification a
/// segment links without a code for a value (#2675), and the project they were asked for.
/// Pages are named `<answer>-0001.json`, ... A value set or code list saved by a fetch
/// from the same catalog is not asked again. Replaces the answers saved before only once all are fetched, then checks
/// them as `compile` will.
/// Then writes the order table, and what a new catalog release changed in it. A refused
/// order writes no table, and names the columns behind the refused bindings.
///
/// # Errors
///
/// `order_on_steward` before any call for mode `order` on a steward's project, the
/// first call's refusals, `api_version` for a catalog of another API major,
/// `answer_invalid` for an answer of the wrong shape, `io`, or `load_answers`'s refusal for
/// the saved set (`mixed_generations` when the catalog was redeployed during the fetch).
///
/// With `order_file` (mode `materialize` only), the order file itself, the answer's
/// `data`, is also written there once the answers are checked, before they are saved: the
/// file the steward's extract runner reads, which the saved answer, wrapped with its
/// `meta`, is not (#2679). `order_file_in_answers` when it would land inside `out`.
pub fn fetch(
    catalog: &Catalog,
    project: &Value,
    mode: Mode,
    out: &Path,
    order_file: Option<&Path>,
) -> Result<Fetched, Vec<Refusal>> {
    // A steward's logical order gives the delivery's spellings in the standard layout's
    // year files, which match no extract (#2726): its mock is the runner's layout only.
    // A `catalog` that is no steward id (missing, not a slug) is left to the catalog's own
    // refusal.
    if let (Mode::Order, Some(steward)) = (mode, project["catalog"].as_str())
        && steward != "global"
        && reg_core::is_slug(steward)
    {
        return Err(vec![Refusal::new(
            "order_on_steward",
            "/catalog",
            format!(
                "this project orders from the {steward} catalog, whose mock follows its order \
                 file: fetch with --mode materialize (--mode order is for the global catalog)"
            ),
        )]);
    }
    fetch_answers(catalog, project, mode, out, order_file).map_err(|r| catalog.redacted(r))
}

/// The order answer to save, what it reads, and the logical order for the order table.
fn ask_order(
    catalog: &Catalog,
    project: &Value,
    mode: Mode,
) -> Result<(Value, Refs, LogicalOrder), Vec<Refusal>> {
    let call = |operation| {
        catalog.call(
            "order",
            &json!({ "operation": operation, "project": project }),
        )
    };
    let order = call(mode.operation())?;
    let (refs, logical) = match mode {
        Mode::Order => {
            let logical = parse::<LogicalOrder>(catalog, &order, mode.file())?;
            (logical_refs(&logical), logical)
        }
        Mode::Materialize => {
            let refs = delivery_refs(&parse::<Manifest>(catalog, &order, mode.file())?);
            // The order table's names, which the order file does not give. Not saved:
            // `compile` reads one order answer.
            let answer = call("order")?;
            if answer["meta"] != order["meta"] {
                return Err(vec![Refusal::new(
                    "mixed_generations",
                    format!("{}: order", catalog.url),
                    "the catalog was redeployed during the fetch: run `reg-mock fetch` again",
                )]);
            }
            let logical = parse::<LogicalOrder>(catalog, &answer, "order")?;
            // Never saved, so `load_answers` does not check them.
            let periods = (logical.entries.iter().map(|e| &e.period))
                .chain(logical.row_keys.iter().map(|k| &k.period));
            check_periods(periods, Path::new("order")).map_err(|r| vec![r])?;
            (refs, logical)
        }
    };
    Ok((order, refs, logical))
}

fn fetch_answers(
    catalog: &Catalog,
    project: &Value,
    mode: Mode,
    out: &Path,
    order_file: Option<&Path>,
) -> Result<Fetched, Vec<Refusal>> {
    let previous = Previous::load(out).map_err(|r| vec![r])?;
    let mut saved: Vec<(PathBuf, Value)> = Vec::new();
    let (order, refs, logical) = match ask_order(catalog, project, mode) {
        Ok(answered) => answered,
        Err(refusals) => return Err(blocked(catalog, project, out, &previous, refusals)),
    };
    // The catalog took it, so a refusal here is this build's own: it reads another project
    // schema.
    let checked = reg_core::project::check(project).map_err(|result| {
        (result.issues.into_iter())
            .map(|i| {
                Refusal::new(
                    "project_invalid",
                    i.path,
                    format!("{}: {}", i.code, i.message),
                )
            })
            .collect::<Vec<_>>()
    })?;
    // The order file the runner reads is the answer's `data`, unwrapped.
    let bare = order_file.map(|path| (path, format!("{:#}\n", order["data"])));
    let meta = order["meta"].clone();
    saved.push((PathBuf::from(mode.file()), order));

    let mut hashes = BTreeSet::new();
    // (classification version, the value set beside it) of the coded segments.
    let mut linked = BTreeSet::new();
    for (i, (kind, arguments)) in segment_calls(&refs).into_iter().enumerate() {
        let name = format!("segments/{:04}-{kind}", i + 1);
        for (path, page) in pages(catalog, "segments", &arguments, &name, &mut saved)? {
            let page: SegmentPage = parse(catalog, &page, &path)?;
            for segment in page.items {
                // A call spans first to last year, of a table's variables together: no
                // list is read that this variable has only in other years.
                let years = refs.years.get(&segment.variable);
                if years.is_some_and(|years| !read_in(years, &segment.period)) {
                    continue;
                }
                let set = segment.value_set.map(|s| s.hash);
                hashes.extend(set.clone());
                if let Some(classification) = segment.classification
                    && segment.coded.as_deref() != Some("no")
                    && segment.identifier != Some(true)
                {
                    linked.insert((classification, set));
                }
            }
        }
    }
    let mut kept = 0;
    // The value sets that hold a code for a value, not only missing-value codes.
    let mut listed = BTreeSet::new();
    for hash in hashes {
        let start = saved.len();
        if let Some(held) = saved_values(out, &hash, &meta) {
            kept += held.len();
            saved.extend(held);
        } else {
            let arguments = args([("value_set", json!(hash))]);
            let name = format!("values/{hash}");
            pages(catalog, "values", &arguments, &name, &mut saved)?;
        }
        for (path, page) in &saved[start..] {
            let page: ValuesPage = parse(catalog, page, &path.display().to_string())?;
            if page.items.iter().any(|item| !item.sentinel) {
                listed.insert(hash.clone());
            }
        }
    }
    // The classifications of the segments without a code for a value: compile draws a
    // column from them, and a code filter's prefixes are matched in them.
    let wanted: BTreeSet<String> = linked
        .into_iter()
        .filter(|(_, set)| set.as_ref().is_none_or(|hash| !listed.contains(hash)))
        .map(|(classification, _)| classification)
        .collect();
    kept += save_codes(catalog, out, wanted, &meta, &mut saved)?;

    // The order file is no answer: inside `out` it could replace one (the saved
    // `manifest.json`), or be read as a stray answer later. Refused before any write.
    if let Some((path, _)) = &bare {
        std::fs::create_dir_all(out).map_err(|e| io(out, &e))?;
        let dir = match path.parent() {
            Some(p) if !p.as_os_str().is_empty() => p,
            _ => Path::new("."),
        };
        if let (Ok(dir), Ok(out)) = (dir.canonicalize(), out.canonicalize())
            && dir.starts_with(&out)
        {
            return Err(vec![Refusal::new(
                "order_file_in_answers",
                path.display().to_string(),
                "write the order file outside the answers directory (--out), e.g. \
                 order_file.json in the project folder",
            )]);
        }
    }
    let answers = saved.len();
    saved.push((PathBuf::from(FETCHED_PROJECT), project.clone()));
    // Read the new set as `compile` will, and report what it changed, before anything saved
    // is replaced: a refused or interrupted fetch keeps what to compare with.
    let staged = load_staged(out, &saved)?;
    let (rows, changes) = report_changes(out, &previous, &checked, &meta, &logical, &staged)?;
    previous.keep(out).map_err(|r| vec![r])?;
    // Before the saved answers and table move: after a failed write, the next fetch still
    // compares, and reports.
    if let Some((path, text)) = bare {
        std::fs::write(path, text).map_err(|e| io(path, &e))?;
    }
    replace_answers(out, &saved)?;
    order_table::write(out, &meta, &rows).map_err(|r| vec![r])?;
    Ok(Fetched {
        answers,
        kept,
        changes,
    })
}

/// `saved` as `load_answers` reads it, from a temporary folder of this process: `out` is
/// committed, so nothing an interrupted fetch leaves belongs there.
fn load_staged(out: &Path, saved: &[(PathBuf, Value)]) -> Result<Answers, Vec<Refusal>> {
    let staging = std::env::temp_dir().join(format!("reg-mock-staging-{}", std::process::id()));
    let loaded = replace_answers(&staging, saved).and_then(|()| {
        load_answers(&staging).map_err(|mut r| {
            let (from, to) = (staging.display().to_string(), out.display().to_string());
            r.at = r.at.replace(&from, &to);
            vec![r]
        })
    });
    let removed = std::fs::remove_dir_all(&staging);
    let loaded = loaded?;
    removed.map_err(|e| io(&staging, &e))?;
    Ok(loaded)
}

/// The order table of `answers`, and the report of what changed in it, written here.
fn report_changes(
    out: &Path,
    previous: &Previous,
    project: &ProjectData,
    meta: &Value,
    logical: &LogicalOrder,
    answers: &Answers,
) -> Result<(Vec<Row>, Option<usize>), Vec<Refusal>> {
    let manifest = match &answers.order {
        Order::Delivery(manifest) => Some(&**manifest),
        Order::Logical(_) => None,
    };
    let rows = order_table::build(logical, &answers.segments, manifest);
    let changes = previous.changes(meta, project, &rows, &answers.values);
    if let Some(lines) = &changes {
        let header = format!(
            "Order changes, catalog {} -> {}.\nEach line: source.column (years): what \
             changed, in the years the project asked for both times.",
            previous.release(),
            order_table::release(meta),
        );
        order_table::write_changes(out, &header, lines).map_err(|r| vec![r])?;
    }
    let changes = changes.map(|lines| lines.len());
    Ok((rows, changes))
}

/// The order's refusals, plus the report of the columns behind them where there is one.
fn blocked(
    catalog: &Catalog,
    project: &Value,
    out: &Path,
    previous: &Previous,
    mut refusals: Vec<Refusal>,
) -> Vec<Refusal> {
    match blocked_report(catalog, project, out, previous, &refusals) {
        Ok(true) => refusals.push(Refusal::new(
            "order_changes",
            out.join(order_table::CHANGES).display().to_string(),
            "what the columns of the refused bindings were, and which variables have their \
             names now",
        )),
        Ok(false) => {}
        Err(more) => refusals.extend(more),
    }
    refusals
}

/// Ask `resolve` which variables of its register have each blocked column's name now, and
/// write the report; `false` when the last answers hold no such column, or came from
/// this same catalog, so the refusal is of the project's own edit.
fn blocked_report(
    catalog: &Catalog,
    project: &Value,
    out: &Path,
    previous: &Previous,
    refusals: &[Refusal],
) -> Result<bool, Vec<Refusal>> {
    let Ok(project) = reg_core::project::check(project) else {
        return Ok(false);
    };
    let errors = refusals
        .iter()
        .filter(|r| r.code == "catalog_refused" && r.message.starts_with("error "));
    let mut lines = Vec::new();
    let mut release = None;
    for (register, columns) in previous.blocked(&project, errors.map(|r| r.at.as_str())) {
        let names: BTreeSet<&str> = columns.iter().map(|c| c.column.as_str()).collect();
        let mut now = BTreeMap::new();
        for batch in names.into_iter().collect::<Vec<_>>().chunks(BATCH) {
            let answer = catalog.call(
                "resolve",
                &json!({ "columns": batch, "register": register }),
            )?;
            let resolved: Resolved = parse(catalog, &answer, "resolve")?;
            if previous.same_catalog(&answer["meta"]) {
                return Ok(false);
            }
            release = Some(order_table::release(&answer["meta"]).to_owned());
            now.extend(resolved.columns.into_iter().map(|c| (c.column, c.matches)));
        }
        lines.extend(columns.iter().map(|c| {
            let has: Vec<String> = (now.get(&c.column).into_iter().flatten())
                .map(|m| {
                    let tables: Vec<String> = m
                        .tables
                        .iter()
                        .map(|t| format!("{} {}", t.fqid, t.period))
                        .collect();
                    format!("{} {:?} ({})", m.fqid, m.name, tables.join(", "))
                })
                .collect();
            let has = if has.is_empty() {
                format!("no variable of {register} has this column name now")
            } else {
                format!("this column name is now under {}", has.join(", "))
            };
            format!("{}: was {} {:?}; {has}", c.at, c.variable, c.name)
        }));
    }
    let Some(release) = release else {
        return Ok(false);
    };
    let header = format!(
        "The order is blocked at catalog {release}: there is no new order table, and the \
         table and saved answers are still those of catalog {}.\nEach line: source.column \
         (years) behind a refused binding, what it was, and which variables have the \
         column name now.",
        previous.release(),
    );
    order_table::write_changes(out, &header, &lines).map_err(|r| vec![r])?;
    Ok(true)
}

/// Add each classification version's code list to `saved`, the one `out` holds where it is
/// still current, and count those kept.
fn save_codes(
    catalog: &Catalog,
    out: &Path,
    versions: BTreeSet<String>,
    meta: &Value,
    saved: &mut Vec<(PathBuf, Value)>,
) -> Result<usize, Vec<Refusal>> {
    let mut kept = 0;
    for version in versions {
        let name = PathBuf::from(format!(
            "classifications/{}.json",
            version.replace('/', "_")
        ));
        if let Some(held) = saved_codes(out, &name, &version, meta) {
            kept += 1;
            saved.push((name, held));
        } else {
            let document = catalog.codes(&version)?;
            let at = name.display().to_string();
            let list: ClassificationCodes = parse(catalog, &document, &at)?;
            if list.classification != version {
                return Err(vec![Refusal::new(
                    "answer_invalid",
                    at,
                    format!(
                        "the catalog answered with the codes of {} when asked for {version}",
                        list.classification
                    ),
                )]);
            }
            saved.push((name, document));
        }
    }
    Ok(kept)
}

fn io(path: &Path, e: &std::io::Error) -> Vec<Refusal> {
    vec![Refusal::io(path, e)]
}

/// Write `saved` into `out` in place of the answers and project saved there before.
fn replace_answers(out: &Path, saved: &[(PathBuf, Value)]) -> Result<(), Vec<Refusal>> {
    let stale = [
        "order.json",
        "manifest.json",
        "segments",
        "values",
        "classifications",
        FETCHED_PROJECT,
    ];
    for stale in stale {
        let path = out.join(stale);
        let removed = if path.is_dir() {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        };
        match removed {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(io(&path, &e)),
            _ => {}
        }
    }
    for dir in ["segments", "values"] {
        std::fs::create_dir_all(out.join(dir)).map_err(|e| io(&out.join(dir), &e))?;
    }
    for (path, document) in saved {
        let path = out.join(path);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| io(dir, &e))?;
        }
        let text = format!("{document:#}\n");
        std::fs::write(&path, text).map_err(|e| io(&path, &e))?;
    }
    Ok(())
}

/// Every page of a value set as an earlier fetch saved it in `out`, when they still are its
/// whole answer: each a values page of `hash` with the order answer's `meta` (so the same
/// generation and holdings), `next_cursor` leading to a last `null`, and together
/// `n_items` distinct codes. Anything else is asked again. Each page asked again costs a
/// call under the rate limit.
fn saved_values(out: &Path, hash: &str, meta: &Value) -> Option<Vec<(PathBuf, Value)>> {
    let mut pages = Vec::new();
    let (mut codes, mut count) = (BTreeSet::new(), 0);
    for number in 1.. {
        let path = PathBuf::from(format!("values/{hash}-{number:04}.json"));
        let page: Value = serde_json::from_slice(&std::fs::read(out.join(&path)).ok()?).ok()?;
        // Present, not only absent-as-`None`: a document without it is no page.
        let last = page["data"].get("next_cursor")?.is_null();
        let data = ValuesPage::deserialize(&page["data"]).ok()?;
        if page["meta"] != *meta || data.value_set.hash != hash {
            return None;
        }
        count += data.items.len();
        codes.extend(data.items.into_iter().map(|item| item.code));
        pages.push((path, page));
        if last {
            let whole = data.value_set.n_items == Some(count) && codes.len() == count;
            return whole.then_some(pages);
        }
    }
    None
}

/// A classification's code list as an earlier fetch saved it at `name` in `out`, when it
/// still is that version's answer: with the order answer's `meta`, so the same catalog.
fn saved_codes(out: &Path, name: &Path, version: &str, meta: &Value) -> Option<Value> {
    let document: Value = serde_json::from_slice(&std::fs::read(out.join(name)).ok()?).ok()?;
    let data = ClassificationCodes::deserialize(&document["data"]).ok()?;
    (document["meta"] == *meta && data.classification == version).then_some(document)
}

fn args<const N: usize>(pairs: [(&str, Value); N]) -> Map<String, Value> {
    pairs.into_iter().map(|(k, v)| (k.to_owned(), v)).collect()
}

/// What the order reads.
struct Refs {
    /// Table → its variables.
    tables: BTreeMap<String, Vec<String>>,
    /// The variables of its row keys, which may have no segment in their table.
    unbound: BTreeSet<String>,
    /// By table and by variable (one namespace of ids), the years `compile` reads it over.
    years: BTreeMap<String, Years>,
}

/// The `segments` calls, each with what it asks about: every table with its variables
/// in batches, then each unbound variable.
fn segment_calls(refs: &Refs) -> Vec<(&'static str, Map<String, Value>)> {
    let mut calls = Vec::new();
    for (table, variables) in &refs.tables {
        for batch in variables.chunks(BATCH) {
            let mut arguments = args([("ref", json!(table)), ("variable", json!(batch))]);
            arguments.extend(period(&refs.years[table]));
            calls.push(("table", arguments));
        }
    }
    for variable in &refs.unbound {
        let mut arguments = args([("ref", json!(variable))]);
        arguments.extend(period(&refs.years[variable]));
        calls.push(("variable", arguments));
    }
    calls
}

/// Calendar years, `None` among them for a reference without a period.
type Years = BTreeSet<Option<i32>>;

fn calendar_years(period: &Period) -> Vec<Option<i32>> {
    match years(period, false) {
        Ok(Some(years)) => years.into_iter().map(Some).collect(),
        // A period open at one end, which `compile` refuses, asks for every year too.
        Ok(None) | Err(()) => vec![None],
    }
}

/// Whether a row over `period` holds any of `years`.
fn read_in(years: &Years, period: &Period) -> bool {
    years.contains(&None)
        || calendar_years(period)
            .iter()
            .any(|year| year.is_none() || years.contains(year))
}

/// The `period` argument of a `segments` call: from the first year to the last, or none
/// (every year) where a reference has no period.
// simplify: one range per call, so rows of a gap's years or of another variable's are
// read too (no code list of theirs is); split the call if their pages show up.
fn period(years: &Years) -> Option<(String, Value)> {
    let (first, last) = ((*years.first()?)?, (*years.last()?)?);
    let range = if first == last {
        first.to_string()
    } else {
        format!("{first}..{last}")
    };
    Some(("period".to_owned(), json!(range)))
}

fn logical_refs(order: &LogicalOrder) -> Refs {
    let mut tables: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut unbound = BTreeSet::new();
    let mut years: BTreeMap<String, Years> = BTreeMap::new();
    for entry in &order.entries {
        tables
            .entry(entry.table.clone())
            .or_default()
            .insert(entry.variable.clone());
        for id in [&entry.table, &entry.variable] {
            years
                .entry(id.clone())
                .or_default()
                .extend(calendar_years(&entry.period));
        }
    }
    for keys in &order.row_keys {
        for column in &keys.columns {
            tables
                .entry(keys.table.clone())
                .or_default()
                .insert(column.variable.clone());
            unbound.insert(column.variable.clone());
            for id in [&keys.table, &column.variable] {
                years
                    .entry(id.clone())
                    .or_default()
                    .extend(calendar_years(&keys.period));
            }
        }
    }
    Refs {
        tables: into_lists(tables),
        unbound,
        years,
    }
}

fn delivery_refs(manifest: &Manifest) -> Refs {
    let mut tables: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut unbound = BTreeSet::new();
    let mut years: BTreeMap<String, Years> = BTreeMap::new();
    for file in &manifest.files {
        let refs = || file.columns.iter().flat_map(|c| &c.refs);
        // `compile` reads every column of a file over all the file's years: those of
        // its references, or of the one year its delivery holds (`delivery_files`).
        let mut read: Years = refs().flat_map(|r| calendar_years(&r.period)).collect();
        if read.iter().any(Option::is_some) {
            read.remove(&None);
        }
        // A spelling outside the grammar is `compile`'s to refuse.
        if let Some(Ok(Some((_, days)))) = file.delivery.as_deref().map(one_year_delivery) {
            read.extend(days.iter().flat_map(calendar_years));
        }
        // A manual column's references place no variable: the project states its facts.
        for (r, variable) in refs().filter_map(|r| Some((r, r.variable.as_ref()?))) {
            tables
                .entry(r.table.clone())
                .or_default()
                .insert(variable.clone());
            for id in [&r.table, variable] {
                years.entry(id.clone()).or_default().extend(&read);
            }
            if r.binding.is_none() {
                unbound.insert(variable.clone());
            }
        }
    }
    Refs {
        tables: into_lists(tables),
        unbound,
        years,
    }
}

fn into_lists(tables: BTreeMap<String, BTreeSet<String>>) -> BTreeMap<String, Vec<String>> {
    tables
        .into_iter()
        .map(|(t, vs)| (t, vs.into_iter().collect()))
        .collect()
}

/// Every page of a listing, following `next_cursor`, each saved as `<name>-NNNN.json`;
/// returns the new pages.
fn pages(
    catalog: &Catalog,
    tool: &str,
    arguments: &Map<String, Value>,
    name: &str,
    saved: &mut Vec<(PathBuf, Value)>,
) -> Result<Vec<(String, Value)>, Vec<Refusal>> {
    let mut out = Vec::new();
    let mut cursor: Option<String> = None;
    for number in 1.. {
        let mut arguments = arguments.clone();
        arguments.insert("limit".into(), json!(BATCH));
        if let Some(cursor) = cursor.take() {
            arguments.insert("cursor".into(), json!(cursor));
        }
        let page = catalog.call(tool, &Value::Object(arguments))?;
        let path = format!("{name}-{number:04}.json");
        cursor = page["data"]["next_cursor"].as_str().map(str::to_owned);
        saved.push((PathBuf::from(&path), page.clone()));
        out.push((path, page));
        if cursor.is_none() {
            break;
        }
    }
    Ok(out)
}

/// The `data` of a live answer, `at` the file it is saved as. Another API major is refused
/// at the catalog's URL.
fn parse<T: DeserializeOwned>(
    catalog: &Catalog,
    document: &Value,
    at: &str,
) -> Result<T, Vec<Refusal>> {
    // Before a field is read: another API major's are not these. A missing version fails
    // the decode.
    if let Some(api) = document["meta"]["api_version"].as_str() {
        check_api(
            api,
            &catalog.url,
            "ask whoever runs the server (for a data holder's catalog, the data holder) to \
             update it to the latest regkit release, then fetch again",
        )
        .map_err(|r| vec![r])?;
    }
    serde_json::from_value::<Envelope<T>>(document.clone())
        .map(|e| e.data)
        .map_err(|e| {
            vec![Refusal::new(
                "answer_invalid",
                at,
                format!("the catalog's answer is not the expected document ({e}): is the catalog URL right?"),
            )]
        })
}
