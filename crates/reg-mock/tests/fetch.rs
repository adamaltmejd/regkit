//! `reg-mock fetch` against a stub catalog on a local port (the network is the process
//! boundary). It must wait out the rate limit's 429, follow `next_cursor` to the last
//! page, and replace the answers saved before with exactly the layout `compile` reads
//! (DESIGN.md, "Compile"), with the whole code list of each classification linked without
//! a code for a value and no other, then not ask again for a value set or a code list it
//! holds from the same catalog. It asks `segments` for the ordered years and no value set a
//! variable has only outside them. A regression that gives up on a 429, saves only a first
//! page, names pages otherwise, leaves a stale page behind, asks for held answers again,
//! keeps a held one of another generation or one that is not its whole answer, or asks for
//! years nobody ordered fails here.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

/// Each call the stub answers, as `tests/fixtures/fetch_catalog.json` states them: (tool,
/// arguments) over `/mcp`, or ("GET", path) → the document.
fn serve(answers: Vec<(Value, Value)>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a local port");
    let url = format!("http://{}/mcp", listener.local_addr().expect("bound"));
    std::thread::spawn(move || {
        let mut limited = false;
        for stream in listener.incoming() {
            let mut stream = stream.expect("a connection");
            let mut reader = BufReader::new(stream.try_clone().expect("a stream"));
            let mut length = 0;
            let mut start = String::new();
            reader.read_line(&mut start).expect("a request line");
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).expect("a header");
                if line == "\r\n" {
                    break;
                }
                if let Some((name, value)) = line.split_once(':')
                    && name.eq_ignore_ascii_case("content-length")
                {
                    length = value.trim().parse().expect("a length");
                }
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).expect("the body");
            let get = start.strip_prefix("GET ").and_then(|s| s.split(' ').next());
            let called = get.map_or_else(
                || {
                    let request: Value = serde_json::from_slice(&body).expect("JSON-RPC");
                    json!([request["params"]["name"], request["params"]["arguments"]])
                },
                |path| json!(["GET", path]),
            );
            let (status, reply) = if limited {
                let document = answers
                    .iter()
                    .find(|(call, _)| *call == called)
                    .map_or_else(
                        || panic!("unexpected call {called}"),
                        |(_, document)| document.clone(),
                    );
                let reply = if get.is_some() {
                    document
                } else {
                    let refused = document.get("error").is_some();
                    let result = json!({"isError": refused, "structuredContent": document});
                    json!({"jsonrpc": "2.0", "id": 1, "result": result})
                };
                ("200 OK", reply.to_string())
            } else {
                limited = true;
                ("429 Too Many Requests\r\nretry-after: 0", String::new())
            };
            write!(
                stream,
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\n\
                 content-length: {}\r\nconnection: close\r\n\r\n{reply}",
                reply.len()
            )
            .expect("a reply");
        }
    });
    url
}

#[test]
fn fetch_saves_every_page_after_a_rate_limit() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fetch_catalog.json");
    let fixture: Value =
        serde_json::from_slice(&std::fs::read(fixture).expect("fixture")).expect("JSON");
    let mut expected = BTreeMap::new();
    let mut answers = Vec::new();
    for call in fixture["calls"].as_array().expect("calls") {
        let saved_as = call["saved_as"].as_str().expect("a file name");
        expected.insert(saved_as.to_owned(), call["document"].clone());
        let called = call.get("get").map_or_else(
            || json!([call["tool"], call["arguments"]]),
            |path| json!(["GET", path]),
        );
        answers.push((called, call["document"].clone()));
    }
    expected.insert(
        "fetched_project.json".to_owned(),
        fixture["project"].clone(),
    );

    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("reg-mock-fetch");
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(out.join("values")).expect("a directory");
    std::fs::write(out.join("values/stale-0001.json"), "{}").expect("a stale page");
    std::fs::write(out.join("manifest.json"), "{}").expect("a stale order answer");
    let project = out.with_extension("project.json");
    std::fs::write(&project, fixture["project"].to_string()).expect("the project");

    let fetch = |answers: Vec<(Value, Value)>| {
        let url = serve(answers);
        let run = Command::new(env!("CARGO_BIN_EXE_reg-mock"))
            .env("HOME", &out)
            .env_remove("XDG_CONFIG_HOME")
            .args(["fetch", "--catalog", &url, "--mode", "order", "--project"])
            .arg(&project)
            .arg("--out")
            .arg(&out)
            .output()
            .expect("runs");
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
        let mut saved = BTreeMap::new();
        for sub in ["", "segments", "values", "classifications"] {
            let dir = out.join(sub);
            for entry in std::fs::read_dir(&dir).expect("written") {
                let path = entry.expect("an entry").path();
                if path.is_file() && path.extension().is_some_and(|e| e == "json") {
                    let name = path.strip_prefix(&out).expect("inside").to_string_lossy();
                    let document: Value =
                        serde_json::from_slice(&std::fs::read(&path).expect("readable"))
                            .expect("JSON");
                    saved.insert(name.replace('\\', "/"), document);
                }
            }
        }
        saved
    };

    assert_eq!(fetch(answers.clone()), expected);
    // The value pages and the code list are held: a catalog that would not answer for them
    // is not asked.
    let without_held = answers
        .iter()
        .filter(|(call, _)| call[0] != "GET" && call[1].get("value_set").is_none())
        .cloned()
        .collect();
    assert_eq!(fetch(without_held), expected);
    // A held page of another generation, or of another set, is asked for again.
    let held = out.join("values/v1-0002.json");
    for (from, to) in [("\"g1\"", "\"g0\""), ("\"v1\"", "\"v2\"")] {
        let text = std::fs::read_to_string(&held).expect("a page");
        assert!(text.contains(from), "{from}");
        std::fs::write(&held, text.replace(from, to)).expect("a page changed");
        assert_eq!(fetch(answers.clone()), expected, "{from}");
    }
    // A held list of another generation, or of another version, is asked for again.
    let held = out.join("classifications/class_icd_icd-10-se.json");
    for (from, to) in [("\"g1\"", "\"g0\""), ("icd-10-se", "icd-9")] {
        let text = std::fs::read_to_string(&held).expect("a list");
        assert!(text.contains(from), "{from}");
        std::fs::write(&held, text.replace(from, to)).expect("a list changed");
        assert_eq!(fetch(answers.clone()), expected, "{from}");
    }
}

/// One `fetch` against a stub of `catalog`: its `order` answer (and `manifest`, a
/// steward's) and its other calls. Returns the exit code and stderr.
fn fetch_order(out: &Path, mode: &str, project: &Value, catalog: &Value) -> (Option<i32>, String) {
    let mut answers = Vec::new();
    for (operation, document) in [("order", "order"), ("materialize_order", "manifest")] {
        if let Some(document) = catalog.get(document) {
            let order = json!(["order", {"operation": operation, "project": project}]);
            answers.push((order, document.clone()));
        }
    }
    for call in catalog["calls"].as_array().expect("calls") {
        let called = json!([call["tool"], call["arguments"]]);
        answers.push((called, call["document"].clone()));
    }
    let file = out.with_extension("project.json");
    std::fs::write(&file, project.to_string()).expect("the project");
    let url = serve(answers);
    let run = Command::new(env!("CARGO_BIN_EXE_reg-mock"))
        .env("HOME", out)
        .env_remove("XDG_CONFIG_HOME")
        .args(["fetch", "--catalog", &url, "--mode", mode, "--project"])
        .arg(&file)
        .arg("--out")
        .arg(out)
        .output()
        .expect("runs");
    let stderr = String::from_utf8_lossy(&run.stderr).into_owned();
    (run.status.code(), stderr)
}

/// The lines of `out`'s report, under a header naming `releases`.
fn assert_report(out: &Path, expected: &Value, releases: &str) {
    let text = std::fs::read_to_string(out.join("order_changes.txt")).expect("a report");
    let (header, lines) = text.split_once("\n\n").expect("a header");
    assert!(header.contains(releases), "{header}");
    assert_eq!(&json!(lines.lines().collect::<Vec<_>>()), expected);
}

/// What a later catalog changed in the project's order is reported, by column and year:
/// first against the saved answers, where there is no table yet. A column the project
/// itself unbound and a year only it added are not; a row key carried from another table
/// is. A fetch refused half way loses nothing: the next one still reports. A refused order
/// keeps the table and names what is behind the refused binding. A regression that pairs
/// the wrong rows, reports the project's own edits, compares a refused fetch's answers
/// with themselves, or rewrites the report when nothing changed fails here.
#[test]
fn fetch_reports_what_a_new_catalog_changed_in_the_order() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/order_changes.json");
    let fixture: Value =
        serde_json::from_slice(&std::fs::read(fixture).expect("fixture")).expect("JSON");
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("reg-mock-order-changes");
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(&out).expect("a directory");
    let fetch = |catalog: &Value, project: &str| {
        fetch_order(&out, "order", &fixture["projects"][project], catalog)
    };
    let report = out.join("order_changes.txt");
    let lines = |expected: &str, releases: &str| {
        assert_report(&out, &fixture[expected], releases);
    };

    let (code, stderr) = fetch(&fixture["before"], "before");
    assert_eq!(code, Some(0), "{stderr}");
    assert!(!report.exists());
    std::fs::remove_file(out.join("order_table.csv")).expect("a table");

    // Redeployed during the fetch: the value pages are of another generation.
    let mut redeployed = fixture["after"].clone();
    redeployed["calls"][2]["document"]["meta"]["generation"] = json!("g9");
    let (code, stderr) = fetch(&redeployed, "after");
    assert_eq!(code, Some(2), "{stderr}");
    assert!(
        stderr.contains("\"code\":\"mixed_generations\""),
        "{stderr}"
    );

    let (code, stderr) = fetch(&fixture["after"], "after");
    assert_eq!(code, Some(0), "{stderr}");
    lines("report", "0.1.0 -> 0.2.0");

    std::fs::remove_file(&report).expect("a report");
    let (code, stderr) = fetch(&fixture["after"], "after");
    assert_eq!(code, Some(0), "{stderr}");
    assert!(!report.exists());

    let table = std::fs::read(out.join("order_table.csv")).expect("a table");
    let (code, stderr) = fetch(&fixture["blocked"], "after");
    assert_eq!(code, Some(2), "{stderr}");
    assert!(stderr.contains("\"code\":\"order_changes\""), "{stderr}");
    lines("blocked_report", "catalog 0.3.0");
    assert_eq!(
        std::fs::read(out.join("order_table.csv")).expect("kept"),
        table
    );
}

/// A steward's files name a column as the steward holds it, and its stored type is the one
/// reported. An `order` answer from another catalog than the manifest is refused, as the
/// table would mix the two. A regression that matches the catalog's spelling alone, and so
/// misses the stored type, or takes the second answer as it comes, fails here.
#[test]
fn fetch_reports_a_stewards_stored_type_and_refuses_two_catalogs() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/order_changes.json");
    let fixture: Value =
        serde_json::from_slice(&std::fs::read(fixture).expect("fixture")).expect("JSON");
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("reg-mock-steward-changes");
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(&out).expect("a directory");
    let project = &fixture["steward_project"];
    let fetch = |catalog: &Value| fetch_order(&out, "materialize", project, catalog);

    let (code, stderr) = fetch(&fixture["steward_before"]);
    assert_eq!(code, Some(0), "{stderr}");
    let (code, stderr) = fetch(&fixture["steward_after"]);
    assert_eq!(code, Some(0), "{stderr}");
    assert_report(&out, &fixture["steward_report"], "g1 -> g2");

    let mut redeployed = fixture["steward_after"].clone();
    redeployed["order"]["meta"]["generation"] = json!("g9");
    let (code, stderr) = fetch(&redeployed);
    assert_eq!(code, Some(2), "{stderr}");
    assert!(
        stderr.contains("\"code\":\"mixed_generations\""),
        "{stderr}"
    );
}

/// A catalog one API major behind is refused before its fields are read: by `fetch` on
/// its first answer, leaving the saved answers as they were, and by `compile` on an answer
/// saved from it. The `data` here is one neither could decode. A regression that drops
/// either check, and so reads what another major names differently, or that replaces the
/// answers before the check, fails here.
#[test]
fn an_answer_of_another_api_major_is_refused() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("reg-mock-api-major");
    std::fs::create_dir_all(&dir).expect("a directory");
    let older = json!({"data": {}, "meta": {"api_version": "11.0.0", "generation": "g1"}});
    let project = dir.join("project.json");
    std::fs::write(&project, "{}").expect("the project");
    let rules = dir.join("rules.json");
    std::fs::write(&rules, r#"{"version": 3, "sources": {}}"#).expect("the rules");
    let saved = dir.join("order.json");
    std::fs::write(&saved, older.to_string()).expect("a saved answer");
    let url = serve(vec![(
        json!(["order", {"operation": "order", "project": {}}]),
        older.clone(),
    )]);
    let run = |args: &[&str]| {
        let run = Command::new(env!("CARGO_BIN_EXE_reg-mock"))
            .env("HOME", &dir)
            .env_remove("XDG_CONFIG_HOME")
            .args(args)
            .arg("--project")
            .arg(&project)
            .output()
            .expect("runs");
        assert_eq!(run.status.code(), Some(2), "{args:?}");
        let stderr = String::from_utf8_lossy(&run.stderr);
        assert!(stderr.contains("\"code\":\"api_version\""), "{stderr}");
    };
    let path = |p: &Path| p.to_str().expect("a UTF-8 path").to_owned();
    run(&[
        "fetch",
        "--catalog",
        &url,
        "--mode",
        "order",
        "--out",
        &path(&dir),
    ]);
    assert_eq!(
        std::fs::read_to_string(&saved).expect("kept"),
        older.to_string()
    );
    run(&[
        "compile",
        "--rules",
        &path(&rules),
        "--answers",
        &path(&dir),
        "--out",
        &path(&dir.join("spec.json")),
    ]);
}

/// Answers `calls` calls: the login redirect, or an echo of the credential headers for a
/// credentialed call. Returns the request headers seen, lowercased.
fn access_stub(listener: TcpListener, calls: usize) -> std::thread::JoinHandle<Vec<String>> {
    std::thread::spawn(move || {
        let mut seen = Vec::new();
        for _ in 0..calls {
            // A deadline, so a client that never connects fails the test instead of hanging it.
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
            let mut stream = loop {
                match listener.accept() {
                    Ok((stream, _)) => break stream,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        assert!(std::time::Instant::now() < deadline, "no connection");
                        std::thread::sleep(std::time::Duration::from_millis(20));
                    }
                    Err(e) => panic!("accept: {e}"),
                }
            };
            stream.set_nonblocking(false).expect("blocking");
            stream
                .set_read_timeout(Some(std::time::Duration::from_secs(20)))
                .expect("a read timeout");
            let mut reader = BufReader::new(stream.try_clone().expect("a stream"));
            let mut headers = String::new();
            loop {
                let mut line = String::new();
                let read = reader.read_line(&mut line).expect("a header");
                if read == 0 || line == "\r\n" {
                    break;
                }
                headers.push_str(&line);
            }
            // A credentialed call gets a reply that echoes the credentials back, as a
            // misbehaving endpoint might; any other call meets the login redirect.
            let echo: String = headers
                .lines()
                .filter(|l| {
                    let l = l.to_ascii_lowercase();
                    l.starts_with("cf-access-") || l.starts_with("authorization:")
                })
                .collect::<Vec<_>>()
                .join("\n");
            if echo.is_empty() {
                write!(
                    stream,
                    "HTTP/1.1 302 Found\r\nlocation: https://team.cloudflareaccess.com/login\r\n\
                     content-length: 0\r\nconnection: close\r\n\r\n"
                )
            } else {
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\ncontent-type: text/plain\r\n\
                     content-length: {}\r\nconnection: close\r\n\r\n{echo}",
                    echo.len()
                )
            }
            .expect("a reply");
            seen.push(headers.to_ascii_lowercase());
        }
        seen
    })
}

/// A steward behind a sign-in: the call carries both Access headers, or the password as
/// `Authorization: Bearer`, only to the host `STEWARD_HOST` names; a call that meets the
/// login redirect is refused as `access_required`, and a reply that echoes the credential
/// back is printed with it redacted. A token for plain http to a remote host (even one
/// hidden behind a loopback prefix in the user-info) is refused before any request. A
/// regression that sends a credential to another host, drops or misnames its headers,
/// follows the redirect, trusts the URL prefix or echoes the secret fails here.
#[test]
fn fetch_sends_access_headers_only_to_the_steward() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a local port");
    listener.set_nonblocking(true).expect("nonblocking");
    let url = format!("http://{}/mcp", listener.local_addr().expect("bound"));
    let seen = access_stub(listener, 4);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("reg-mock-access");
    std::fs::create_dir_all(&dir).expect("a directory");
    let project = dir.join("project.json");
    std::fs::write(&project, "{}").expect("the project");
    let run = |catalog: &str, host: Option<&str>, password: bool| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_reg-mock"));
        command
            .args([
                "fetch",
                "--catalog",
                catalog,
                "--mode",
                "order",
                "--project",
            ])
            .arg(&project)
            .arg("--out")
            .arg(&dir)
            .env("HOME", &dir)
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("CF_ACCESS_CLIENT_ID")
            .env_remove("CF_ACCESS_CLIENT_SECRET")
            .env_remove("STEWARD_PASSWORD")
            .env_remove("STEWARD_HOST");
        if let Some(host) = host {
            command.env("STEWARD_HOST", host);
            if password {
                command.env("STEWARD_PASSWORD", "pa55-value");
            } else {
                command
                    .env("CF_ACCESS_CLIENT_ID", "id-123.access")
                    .env("CF_ACCESS_CLIENT_SECRET", "s3cret-value");
            }
        }
        command.output().expect("runs")
    };
    let without = run(&url, None, false);
    let other_host = run(&url, Some("steward.example"), false);
    let steward = run(&url, Some("127.0.0.1"), false);
    let password = run(&url, Some("127.0.0.1"), true);
    let userinfo = run(
        "http://127.0.0.1@evil.example/mcp",
        Some("evil.example"),
        false,
    );
    let seen = seen.join().expect("the stub");
    assert!(!seen[0].contains("cf-access-client"));
    assert!(!seen[1].contains("cf-access-client"));
    assert!(seen[2].contains("cf-access-client-id: id-123.access\r\n"));
    assert!(seen[2].contains("cf-access-client-secret: s3cret-value\r\n"));
    assert!(seen[3].contains("authorization: bearer pa55-value\r\n"));
    for run in [without, other_host] {
        assert_eq!(run.status.code(), Some(2));
        let stderr = String::from_utf8_lossy(&run.stderr);
        assert!(stderr.contains("\"code\":\"access_required\""), "{stderr}");
    }
    assert_eq!(steward.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&steward.stderr);
    assert!(
        stderr.contains("\"code\":\"catalog_unreadable\""),
        "{stderr}"
    );
    assert!(stderr.contains("[redacted]"), "{stderr}");
    assert!(!stderr.contains("s3cret-value") && !stderr.contains("id-123.access"));
    let stderr = String::from_utf8_lossy(&password.stderr);
    assert!(
        stderr.contains("[redacted]") && !stderr.contains("pa55-value"),
        "{stderr}"
    );
    assert_eq!(userinfo.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&userinfo.stderr);
    assert!(
        stderr.contains("\"code\":\"access_credentials\""),
        "{stderr}"
    );
    assert!(!stderr.contains("s3cret-value"));
}

/// A steward's project in mode `order` is refused before any call, naming `materialize`
/// (maintainer, #2726): that mode's standard layout carries the delivery's spellings in
/// year files no extract writes. Fails if fetch calls the catalog (the URL is a closed
/// port, so a call is `network`) or stops refusing.
#[test]
fn fetch_refuses_order_mode_on_a_steward() {
    let port = TcpListener::bind("127.0.0.1:0")
        .expect("a local port")
        .local_addr()
        .expect("bound")
        .port();
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("reg-mock-fetch-steward");
    let project = out.with_extension("project.json");
    std::fs::write(&project, json!({"catalog": "swecov"}).to_string()).expect("the project");
    let run = Command::new(env!("CARGO_BIN_EXE_reg-mock"))
        .env("HOME", &out)
        .env_remove("XDG_CONFIG_HOME")
        .args([
            "fetch",
            "--catalog",
            &format!("http://127.0.0.1:{port}/mcp"),
        ])
        .args(["--mode", "order", "--project"])
        .arg(&project)
        .arg("--out")
        .arg(&out)
        .output()
        .expect("runs");
    assert_eq!(run.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(stderr.contains("\"code\":\"order_on_steward\""), "{stderr}");
    assert!(stderr.contains("\"at\":\"/catalog\""), "{stderr}");
    assert!(stderr.contains("--mode materialize"), "{stderr}");
}

/// The per-host credentials file (`~/.config/regkit/credentials`) gives `fetch` the
/// credential without any environment variable, for the host whose table it is; a file
/// others can read is refused as `access_credentials` before any request, without its
/// contents. A regression that ignores the file, sends it to another host or accepts a
/// mode of 644 fails here.
#[cfg(unix)]
#[test]
fn fetch_reads_the_credentials_file_and_refuses_a_readable_one() {
    use std::os::unix::fs::PermissionsExt;
    let listener = TcpListener::bind("127.0.0.1:0").expect("a local port");
    listener.set_nonblocking(true).expect("nonblocking");
    let url = format!("http://{}/mcp", listener.local_addr().expect("bound"));
    let seen = access_stub(listener, 2);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("reg-mock-credentials-file");
    let config = dir.join(".config").join("regkit");
    std::fs::create_dir_all(&config).expect("a directory");
    let project = dir.join("project.json");
    std::fs::write(&project, "{}").expect("the project");
    let file = config.join("credentials");
    let run = |mode: u32, host: &str| {
        std::fs::write(&file, format!("[\"{host}\"]\npassword = \"fi1e-pa55\"\n"))
            .expect("the file");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(mode)).expect("mode");
        Command::new(env!("CARGO_BIN_EXE_reg-mock"))
            .args(["fetch", "--catalog", &url, "--mode", "order", "--project"])
            .arg(&project)
            .arg("--out")
            .arg(&dir)
            .env("HOME", &dir)
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("CF_ACCESS_CLIENT_ID")
            .env_remove("CF_ACCESS_CLIENT_SECRET")
            .env_remove("STEWARD_PASSWORD")
            .env_remove("STEWARD_HOST")
            .output()
            .expect("runs")
    };
    let other = run(0o600, "steward.example");
    let own = run(0o600, "127.0.0.1");
    let open = run(0o644, "127.0.0.1");
    let seen = seen.join().expect("the stub");
    assert_eq!(seen.len(), 2, "the readable file sent no request");
    assert!(!seen[0].contains("authorization"));
    assert!(seen[1].contains("authorization: bearer fi1e-pa55\r\n"));
    let stderr = String::from_utf8_lossy(&other.stderr);
    assert!(stderr.contains("\"code\":\"access_required\""), "{stderr}");
    assert_eq!(own.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&open.stderr);
    assert!(
        stderr.contains("\"code\":\"access_credentials\""),
        "{stderr}"
    );
    assert!(
        stderr.contains("chmod 600") && !stderr.contains("fi1e-pa55"),
        "{stderr}"
    );
}
