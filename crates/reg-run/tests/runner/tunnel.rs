//! `reg-run connect` through `reg-run tunnel` (DESIGN.md, "The tunnel"): its two
//! loopback ports, each relayed to its own runner socket, and what a signal leaves.

use std::fs;
use std::io::Write as _;
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use nix::fcntl::{FcntlArg, OFlag, fcntl};
use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;

use crate::harness::{Server, protocol_header, tcp_request};
use crate::support::scratch;

/// A loopback listener on a free port: kept bound until every port is chosen, so
/// two calls cannot get the same one.
fn free_port() -> (TcpListener, u16) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    (listener, port)
}

/// `connect`, stopped when the case ends.
struct Connect(Child);

impl Drop for Connect {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// `connect` to `srv` at the two ports, with `home` its own. ssh's stand-in drops its
/// options and the host and runs the remote command with the runner's config, after
/// `first` and what an account's rc file might print.
fn connect(
    server: &Server,
    home: &Path,
    first: &str,
    human: u16,
    agent: u16,
    stdout: Stdio,
) -> Connect {
    let bin = home.join("bin");
    fs::create_dir_all(&bin).unwrap();
    std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_reg-run"), bin.join("reg-run")).unwrap();
    let ssh = bin.join("ssh");
    fs::write(
        &ssh,
        format!(
            "#!/bin/sh\nwhile [ \"$1\" != -- ]; do shift; done\nshift 2\n{first}printf 'Welcome to the server'\nREG_RUN_CONFIG='{}' exec \"$@\"\n",
            server.config.display()
        ),
    )
    .unwrap();
    fs::set_permissions(&ssh, fs::Permissions::from_mode(0o755)).unwrap();
    Connect(
        Command::new(env!("CARGO_BIN_EXE_reg-run"))
            .args(["connect", "srv", "--port", &human.to_string(), "--agent"])
            .arg(format!("127.0.0.1:{agent}"))
            .arg("--no-open")
            .env("HOME", home)
            .env_remove("REG_RUN_CONFIG")
            .env_remove("XDG_CONFIG_HOME")
            .env(
                "PATH",
                format!("{}:{}", bin.display(), std::env::var("PATH").unwrap()),
            )
            .stdout(stdout)
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    )
}

/// Waits up to `limit` for `done`.
fn within(limit: Duration, what: &str, mut done: impl FnMut() -> bool) {
    let end = Instant::now() + limit;
    while !done() {
        assert!(Instant::now() < end, "{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The human port asks for the token and the agent port takes the agent API's
/// protocol header, through one tunnel whose account prints startup text with no
/// line end before `reg-run tunnel` starts. Fails if the two ports' streams reach
/// the wrong socket (the human request without a token would be answered
/// `version_mismatch`, the agent request refused 401), or if the first frame after
/// the startup text is lost (no answer: the hold ends).
#[test]
fn connect_relays_each_port_to_its_socket_past_startup_text() {
    let _seen = crate::harness::seen_runner();
    let server = Server::start();
    let home = scratch();
    let ((human_held, human), (agent_held, agent)) = (free_port(), free_port());
    drop((human_held, agent_held));
    let _connect = connect(&server, &home, "", human, agent, Stdio::null());
    // The listeners hold a request until the tunnel is up.
    let human = format!("127.0.0.1:{human}");
    let agent = format!("127.0.0.1:{agent}");
    let ready = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while std::net::TcpStream::connect(&agent).is_err() {
        assert!(std::time::Instant::now() < ready, "connect did not listen");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let releases = "GET /projects/p/releases";
    let (method, path) = releases.split_once(' ').unwrap();
    let protocol = protocol_header();
    let (code, answer) = tcp_request(&agent, method, path, &[&protocol], "");
    assert_eq!(
        (code, answer.as_str()),
        (200, r#"{"releases":[]}"#),
        "agent"
    );
    let (code, _) = tcp_request(&human, method, path, &[], "");
    assert_eq!(code, 401, "human");
}

/// A window closed while `connect` is stuck in a step that does not look at its stop
/// flag, here a line written to a full pipe once it is connected: SIGHUP still ends it,
/// with no token file and nothing left of ssh's process group. Fails if a signal only
/// sets the flag (it never ends), or if that end skips the group's kill (the helper ssh
/// started lives on) or the files.
#[test]
fn a_signal_ends_a_stuck_connect_and_what_it_made() {
    let _seen = crate::harness::seen_runner();
    let server = Server::start();
    let home = scratch();
    let ((human_held, human), (agent_held, agent)) = (free_port(), free_port());
    drop((human_held, agent_held));
    let (_unread, mut full) = std::io::pipe().unwrap();
    let flags = OFlag::from_bits_retain(fcntl(&full, FcntlArg::F_GETFL).unwrap());
    fcntl(&full, FcntlArg::F_SETFL(flags | OFlag::O_NONBLOCK)).unwrap();
    while full.write(&[0; 4096]).is_ok() {}
    while full.write(&[0]).is_ok() {}
    fcntl(&full, FcntlArg::F_SETFL(flags)).unwrap();
    // A process in ssh's group that does not end with its pipes, as a `ProxyCommand`.
    let helper = home.join("helper");
    let first = format!(
        "sleep 60 </dev/null >/dev/null &\necho $! > '{}'\n",
        helper.display()
    );
    let mut connect = connect(&server, &home, &first, human, agent, full.into());
    let kept = |name: &str| home.join(".config/reg-run").join(name);
    within(Duration::from_secs(10), "connect did not connect", || {
        kept("srv.ready").exists()
    });
    // Its first look at the runs follows at once, and `announce`'s "connected to"
    // line, its first on stdout, blocks. Nothing outside shows that: time for one
    // request on a loaded machine.
    std::thread::sleep(Duration::from_secs(2));
    assert!(kept("srv.token").exists(), "no token file to remove");
    let pid = |text: String| Pid::from_raw(text.trim().parse().unwrap());
    let helper = pid(fs::read_to_string(helper).unwrap());
    let signalled = Pid::from_raw(connect.0.id().cast_signed());
    kill(signalled, Signal::SIGHUP).unwrap();
    let mut status = None;
    within(Duration::from_secs(20), "connect did not end", || {
        status = connect.0.try_wait().unwrap();
        status.is_some()
    });
    // 1: ended in the middle of its step; 0 would mean the step did not block.
    assert_eq!(status.and_then(|s| s.code()), Some(1));
    assert!(!kept("srv.token").exists(), "the token file is left");
    within(Duration::from_secs(5), "ssh's group is left", || {
        kill(helper, None).is_err()
    });
}
