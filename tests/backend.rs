//! Runs the real process client against the fake backend binary.
#[cfg(feature = "fake-backend")]
use rust_mirror_gui::job::Spec;
use rust_mirror_gui::job::{discover, Health, Job};
use rust_mirror_gui::ops::{self, SyncMode};
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[cfg(feature = "fake-backend")]
fn fake() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fake-rust-mirror"))
}

#[cfg(feature = "fake-backend")]
fn spec(scenario: &str, step_ms: u32) -> Spec {
    let mut s = ops::sync(
        &fake().to_string_lossy(),
        "mirror.toml",
        "run-1",
        "",
        SyncMode::New,
    );
    s.env = vec![
        ("FAKE_SCENARIO".into(), scenario.into()),
        ("FAKE_STEP_MS".into(), step_ms.to_string()),
    ];
    s
}

fn wait_for(job: &mut Job, timeout: Duration, mut done: impl FnMut(&Job) -> bool) {
    let deadline = Instant::now() + timeout;
    loop {
        job.poll();
        if done(job) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "timed out; health {:?}",
            job.health()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[cfg(feature = "fake-backend")]
fn discover_with(scenario: &str) -> Result<rust_mirror_gui::protocol::BackendVersion, String> {
    // discover() passes no extra environment, so set it process-wide. Other
    // tests set FAKE_SCENARIO on their own child, which overrides this.
    std::env::set_var("FAKE_SCENARIO", scenario);
    let r = discover(&fake(), Duration::from_secs(10));
    std::env::remove_var("FAKE_SCENARIO");
    r
}

#[cfg(feature = "fake-backend")]
#[test]
fn discovery_accepts_and_refuses() {
    // One test so the process-wide FAKE_SCENARIO variable is not raced.
    assert_eq!(discover_with("ok").unwrap().protocol, 1);
    assert!(discover_with("legacy").unwrap_err().contains("unreadable"));
    assert!(discover_with("protocol2")
        .unwrap_err()
        .contains("protocol 2"));
    assert!(discover(
        &PathBuf::from("definitely-not-a-real-program-xyz"),
        Duration::from_secs(5)
    )
    .unwrap_err()
    .contains("Could not start"));
}

#[cfg(feature = "fake-backend")]
#[test]
fn successful_run_reports_progress() {
    let mut job = Job::start(spec("ok", 5), || {}).unwrap();
    wait_for(&mut job, Duration::from_secs(30), Job::finished);
    assert_eq!(job.health(), Health::Succeeded);
    assert!(job.progress.bytes_total > 100_000_000);
    assert_eq!(job.progress.files.len(), 4);
    assert!(job.progress.files.values().all(|f| f.done));
    assert_eq!(job.progress.hello.as_ref().unwrap().command, "sync");
}

#[cfg(feature = "fake-backend")]
#[test]
fn unsigned_manifest_warning_is_visible_and_the_worker_keeps_running() {
    use rust_mirror_gui::job::LogKind;
    let mut job = Job::start(spec("unsigned-manifest", 50), || {}).unwrap();
    wait_for(&mut job, Duration::from_secs(30), |j| {
        j.progress.warning.is_some()
    });
    assert!(matches!(job.health(), Health::Running(_)));
    assert!(job.progress.result.is_none());
    let warning = job.progress.warning.as_ref().unwrap();
    assert_eq!(warning.code, "unsigned_manifest");
    assert_eq!(warning.manifest_sha256, Some("a".repeat(64)));
    assert!(job
        .log
        .iter()
        .any(|line| line.kind == LogKind::Warn && line.text == warning.message));
    assert!(!job
        .log
        .iter()
        .any(|line| line.kind == LogKind::Error || line.text.contains("unrecognised")));
    wait_for(&mut job, Duration::from_secs(30), Job::finished);
    assert_eq!(job.health(), Health::Succeeded);
    assert_eq!(job.progress.warning_count, 1);
    assert_eq!(job.progress.protocol_warnings, 0);
    assert_eq!(job.progress.files.len(), 4);
}

#[cfg(feature = "fake-backend")]
#[test]
fn typed_failure_is_reported() {
    let mut job = Job::start(spec("fail", 5), || {}).unwrap();
    wait_for(&mut job, Duration::from_secs(30), Job::finished);
    match job.health() {
        Health::Failed { kind, .. } => assert_eq!(kind, "network"),
        other => panic!("{other:?}"),
    }
}

#[cfg(feature = "fake-backend")]
#[test]
fn crash_without_result_is_detected() {
    let mut job = Job::start(spec("crash", 5), || {}).unwrap();
    wait_for(&mut job, Duration::from_secs(30), Job::finished);
    assert!(
        matches!(job.health(), Health::ExitedWithoutResult(_)),
        "{:?}",
        job.health()
    );
}

#[cfg(feature = "fake-backend")]
#[test]
fn stop_is_graceful() {
    let mut job = Job::start(spec("ok", 200), || {}).unwrap();
    wait_for(&mut job, Duration::from_secs(30), |j| {
        j.progress.bytes_total > 0
    });
    job.request_stop();
    assert!(matches!(job.health(), Health::Stopping(_)));
    wait_for(&mut job, Duration::from_secs(30), Job::finished);
    match job.health() {
        Health::Failed { kind, .. } => assert_eq!(kind, "cancelled"),
        other => panic!("{other:?}"),
    }
}

#[cfg(feature = "fake-backend")]
#[test]
fn stalled_backend_is_flagged_and_can_be_killed() {
    let mut job = Job::start(spec("stall", 5), || {}).unwrap();
    wait_for(&mut job, Duration::from_secs(30), |j| {
        matches!(j.health(), Health::Stalled(_))
    });
    job.request_stop(); // the stalled fake ignores this
    std::thread::sleep(Duration::from_millis(300));
    job.poll();
    assert!(matches!(job.health(), Health::Stopping(_)));
    job.kill();
    wait_for(&mut job, Duration::from_secs(30), Job::finished);
    assert_eq!(job.health(), Health::Killed);
}

#[cfg(feature = "fake-backend")]
#[test]
fn heartbeats_keep_a_slow_stage_alive() {
    let mut job = Job::start(spec("quiet-stage", 5), || {}).unwrap();
    wait_for(&mut job, Duration::from_secs(30), |j| {
        j.progress
            .stage
            .as_ref()
            .is_some_and(|s| s.index == Some(4))
    });
    std::thread::sleep(Duration::from_secs(6));
    job.poll();
    assert!(
        matches!(job.health(), Health::Running(_)),
        "{:?}",
        job.health()
    );
    job.request_stop();
    wait_for(&mut job, Duration::from_secs(30), Job::finished);
}

#[cfg(feature = "fake-backend")]
#[test]
fn only_state_changes_wake_the_window() {
    // Progress lines must not each wake the window (that redrew it
    // continuously); stages, the result and the end of output still do.
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    let wakes = Arc::new(AtomicUsize::new(0));
    let w = wakes.clone();
    let mut job = Job::start(spec("ok", 5), move || {
        w.fetch_add(1, Ordering::SeqCst);
    })
    .unwrap();
    wait_for(&mut job, Duration::from_secs(30), Job::finished);
    assert_eq!(job.health(), Health::Succeeded);
    let wakes = wakes.load(Ordering::SeqCst) as u64;
    let events = job.progress.events;
    assert!(
        wakes >= 2,
        "result and end of output wake the window ({wakes})"
    );
    assert!(
        wakes * 2 < events,
        "{wakes} wakes for {events} events: progress lines should not wake the window"
    );
}

#[cfg(feature = "fake-backend")]
#[test]
fn a_large_result_line_is_read_whole() {
    // A large crate preview's result is one multi-megabyte line.
    let mut job = Job::start(spec("big-result", 10), || {}).unwrap();
    wait_for(&mut job, Duration::from_secs(30), Job::finished);
    assert_eq!(
        job.health(),
        Health::Succeeded,
        "{:?}",
        job.log.iter().map(|l| l.text.clone()).collect::<Vec<_>>()
    );
    let report = job.progress.result.clone().unwrap().report.unwrap();
    assert_eq!(report["filler"].as_str().unwrap().len(), 3 * 1024 * 1024);
}

#[cfg(feature = "fake-backend")]
#[test]
fn garbage_lines_are_counted_not_fatal() {
    let mut job = Job::start(spec("garbage", 5), || {}).unwrap();
    wait_for(&mut job, Duration::from_secs(30), Job::finished);
    assert_eq!(job.health(), Health::Succeeded);
    assert_eq!(job.progress.protocol_warnings, 2);
}

fn gui_exe() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_rust-mirror-gui"))
}

#[test]
fn built_in_worker_reports_versions() {
    let v = discover(&gui_exe(), Duration::from_secs(20)).unwrap();
    assert_eq!(v.protocol, 1);
    assert_eq!(
        v.library.as_deref(),
        Some(rust_mirror_gui::worker::LIBRARY_VERSION)
    );
}

#[test]
fn built_in_worker_reports_library_errors_as_results() {
    let dir = std::env::temp_dir().join(format!("rmg-test-{}", std::process::id()));
    let missing = dir.join("missing.toml");
    let mut spec = ops::sync(
        &gui_exe().to_string_lossy(),
        &missing.to_string_lossy(),
        &dir.join("out").to_string_lossy(),
        "",
        SyncMode::New,
    );
    spec.env.clear();
    let mut job = Job::start(spec, || {}).unwrap();
    wait_for(&mut job, Duration::from_secs(30), Job::finished);
    assert_eq!(job.progress.hello.as_ref().unwrap().command, "sync");
    match job.health() {
        Health::Failed { kind, message } => {
            assert_eq!(kind, "invalid");
            assert!(message.contains("regular file"), "{message}");
        }
        other => panic!("{other:?}"),
    }
    assert!(!dir.join("out").exists());
}

#[cfg(feature = "fake-backend")]
fn net_spec(
    net: &str,
    settings: &rust_mirror_gui::settings::NetworkSettings,
    password: &str,
) -> Spec {
    let mut s = ops::check_network(&fake().to_string_lossy(), settings, password);
    s.env.push(("FAKE_NET".into(), net.into()));
    s.env.push(("FAKE_STEP_MS".into(), "5".into()));
    s
}

#[cfg(feature = "fake-backend")]
#[test]
fn connection_test_failure_carries_steps_and_presented_certificate() {
    let settings = rust_mirror_gui::settings::NetworkSettings::default();
    let mut job = Job::start(net_spec("tls", &settings, ""), || {}).unwrap();
    wait_for(&mut job, Duration::from_secs(30), Job::finished);
    let outcome = job.progress.result.clone().unwrap();
    let err = outcome.error.unwrap();
    assert_eq!(err.kind, "tls");
    let steps = err.report.unwrap()["steps"].as_array().unwrap().clone();
    let tls = steps.iter().find(|s| s["name"] == "tls").unwrap();
    assert_eq!(tls["status"], "failed");
    assert!(tls["certificates"][0]["issuer"]
        .as_str()
        .unwrap()
        .contains("Example Corp"));
    assert_eq!(
        steps.iter().find(|s| s["name"] == "download").unwrap()["status"],
        "skipped"
    );
}

#[cfg(feature = "fake-backend")]
#[test]
fn proxy_password_reaches_worker_over_stdin_and_cancel_still_works() {
    use rust_mirror_gui::settings::{NetworkSettings, ProxyMode};
    let settings = NetworkSettings {
        mode: ProxyMode::Manual,
        proxy_url: "http://proxy:3128".into(),
        ..Default::default()
    };
    let spec = net_spec("proxy_auth", &settings, "pw-123");
    assert!(!spec
        .args
        .iter()
        .any(|a| a.to_string_lossy().contains("pw-123")));
    let mut job = Job::start(spec, || {}).unwrap();
    wait_for(&mut job, Duration::from_secs(30), Job::finished);
    let report = job
        .progress
        .result
        .clone()
        .unwrap()
        .error
        .unwrap()
        .report
        .unwrap();
    let auth = report["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["name"] == "proxy_auth")
        .unwrap()
        .clone();
    assert!(auth["message"]
        .as_str()
        .unwrap()
        .contains("password supplied: true"));
    assert!(!job.log.iter().any(|l| l.text.contains("pw-123")));
}

#[test]
fn built_in_worker_reads_certificate_details_offline() {
    // Public test certificate only (no key). Diagnostic; nothing is trusted.
    let pem = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/test-ca.pem");
    let mut job = Job::start(ops::inspect_ca(&gui_exe().to_string_lossy(), pem), || {}).unwrap();
    wait_for(&mut job, Duration::from_secs(30), Job::finished);
    assert_eq!(job.health(), Health::Succeeded);
    let report = job.progress.result.clone().unwrap().report.unwrap();
    let cert = &report["certificates"][0];
    assert_eq!(cert["subject"], "CN=Test CA");
    assert_eq!(cert["sha256"].as_str().unwrap().len(), 64);
}

#[test]
fn built_in_worker_requires_both_proxy_username_and_password() {
    use rust_mirror_gui::settings::{NetworkSettings, ProxyMode};
    let net = NetworkSettings {
        mode: ProxyMode::Manual,
        proxy_url: "http://127.0.0.1:9".into(),
        proxy_username: "alice".into(),
        ..Default::default()
    };
    let spec = ops::with_network(
        ops::plan(&gui_exe().to_string_lossy(), "missing.toml", false),
        &net,
        "",
    );
    let mut job = Job::start(spec, || {}).unwrap();
    wait_for(&mut job, Duration::from_secs(30), Job::finished);
    assert!(
        matches!(job.health(), Health::Failed { .. }),
        "{:?}",
        job.health()
    );
}

#[test]
fn built_in_worker_writes_and_reads_a_crate_catalog_offline() {
    let dir = std::env::temp_dir().join(format!("rmg-crates-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let json = dir.join("c.json");
    std::fs::write(
        &json,
        r#"{"crates":{"anyhow":{"version":"1"}},"crate-output":{"base-url":"https://mirror.example/c/"},"crate-network":{"contact":"admin@example.org"}}"#,
    )
    .unwrap();
    let toml = dir.join("c.toml");
    let exe = gui_exe().to_string_lossy().into_owned();
    let mut save = Job::start(
        ops::crates_save(&exe, &json, &toml.to_string_lossy(), false),
        || {},
    )
    .unwrap();
    wait_for(&mut save, Duration::from_secs(30), Job::finished);
    assert_eq!(
        save.health(),
        Health::Succeeded,
        "{:?}",
        save.log.iter().map(|l| l.text.clone()).collect::<Vec<_>>()
    );
    let mut load = Job::start(ops::crates_load(&exe, &toml.to_string_lossy()), || {}).unwrap();
    wait_for(&mut load, Duration::from_secs(30), Job::finished);
    let report = load.progress.result.clone().unwrap().report.unwrap();
    assert_eq!(report["crates"]["anyhow"]["version"], "1");
    // Paste refuses path dependencies with a typed, line-numbered diagnostic.
    let paste = dir.join("p.toml");
    std::fs::write(
        &paste,
        "[dependencies]\nserde = \"1\"\nlocal = { path = \"../x\" }\n",
    )
    .unwrap();
    let mut job = Job::start(ops::crates_paste(&exe, &paste), || {}).unwrap();
    wait_for(&mut job, Duration::from_secs(30), Job::finished);
    let r = job.progress.result.clone().unwrap().report.unwrap();
    assert_eq!(r["accepted"][0], "serde");
    assert_eq!(r["rejected"][0]["kind"], "path");
    assert_eq!(r["rejected"][0]["line"], 3);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn built_in_worker_crate_retention_refuses_without_deleting() {
    let dir = std::env::temp_dir().join(format!("rmg-cret-{}", std::process::id()));
    let ws = dir.join("ws");
    std::fs::create_dir_all(ws.join("keep-me")).unwrap();
    let exe = gui_exe().to_string_lossy().into_owned();
    let catalog = dir.join("c.json");
    std::fs::write(
        &catalog,
        r#"{"crates":{"anyhow":{"version":"1"}},"crate-output":{"base-url":"https://mirror.example/c/"},"crate-network":{"contact":"admin@example.org"}}"#,
    )
    .unwrap();
    // The next-previous mirror is not in the folder: preview refuses.
    let mut job = Job::start(
        ops::crates_retention_preview(
            &exe,
            &catalog,
            &ws.to_string_lossy(),
            &ws.join("missing/mirror").to_string_lossy(),
            "2026-11-13",
        ),
        || {},
    )
    .unwrap();
    wait_for(&mut job, Duration::from_secs(30), Job::finished);
    assert!(
        matches!(job.health(), Health::Failed { .. }),
        "{:?}",
        job.health()
    );
    assert!(!catalog.exists(), "the temporary catalog copy is removed");
    // A plan the library did not produce is refused before any deletion.
    let plan = dir.join("plan.json");
    std::fs::write(&plan, r#"{"schema":99}"#).unwrap();
    let mut job = Job::start(ops::crates_retention_apply(&exe, &plan), || {}).unwrap();
    wait_for(&mut job, Duration::from_secs(30), Job::finished);
    assert!(
        matches!(job.health(), Health::Failed { .. }),
        "{:?}",
        job.health()
    );
    assert!(ws.join("keep-me").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn built_in_worker_previews_and_refuses_cargo_lock_imports_offline() {
    let dir = std::env::temp_dir().join(format!("rmg-lock-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("app")).unwrap();
    let exe = gui_exe().to_string_lossy().into_owned();
    let catalog = dir.join("c.toml");
    let json = dir.join("c.json");
    std::fs::write(
        &json,
        r#"{"crates":{},"crate-output":{"base-url":"https://mirror.example/c/"},"crate-network":{"contact":"admin@example.org"}}"#,
    )
    .unwrap();
    let mut save = Job::start(
        ops::crates_save(&exe, &json, &catalog.to_string_lossy(), false),
        || {},
    )
    .unwrap();
    wait_for(&mut save, Duration::from_secs(30), Job::finished);
    assert_eq!(save.health(), Health::Succeeded);
    let lock = |source: &str| {
        format!(
            "version = 4\n\n[[package]]\nname = \"app\"\nversion = \"0.1.0\"\ndependencies = [\n \"itoa\",\n]\n\n[[package]]\nname = \"itoa\"\nversion = \"1.0.19\"\nsource = \"{source}\"\nchecksum = \"3bd1574e617a9a6c1f8f8181bd7e841e1f20e4277607ef28945765188d6284d4\"\n"
        )
    };
    let path = dir.join("app/Cargo.lock");
    std::fs::write(
        &path,
        lock("registry+https://github.com/rust-lang/crates.io-index"),
    )
    .unwrap();
    let before = std::fs::read(&catalog).unwrap();
    let inputs = vec![("app".to_string(), path.to_string_lossy().into_owned())];
    let mut job = Job::start(
        ops::crates_import_lock(&exe, &catalog.to_string_lossy(), &inputs, false),
        || {},
    )
    .unwrap();
    wait_for(&mut job, Duration::from_secs(30), Job::finished);
    let r = job.progress.result.clone().unwrap().report.unwrap();
    assert_eq!(r["accepted"], true);
    assert_eq!(r["written"], false);
    assert_eq!(r["sources"][0]["action"], "added");
    assert_eq!(r["sources"][0]["added"][0]["name"], "itoa");
    assert_eq!(r["sources"][0]["skipped"][0]["kind"], "local");
    assert_eq!(
        std::fs::read(&catalog).unwrap(),
        before,
        "preview writes nothing"
    );
    // Another registry, with credentials in its URL: refused, never echoed.
    std::fs::write(
        &path,
        lock("registry+https://user:secret@registry.example.com/index"),
    )
    .unwrap();
    let mut job = Job::start(
        ops::crates_import_lock(&exe, &catalog.to_string_lossy(), &inputs, true),
        || {},
    )
    .unwrap();
    wait_for(&mut job, Duration::from_secs(30), Job::finished);
    let err = job.progress.result.clone().unwrap().error.unwrap();
    let report = err.report.unwrap();
    assert_eq!(report["accepted"], false);
    assert_eq!(report["diagnostics"][0]["kind"], "alternate_registry");
    assert_eq!(report["diagnostics"][0]["line"], 13);
    let text: String = job.log.iter().map(|l| l.text.clone()).collect();
    assert!(!text.contains("secret") && !report.to_string().contains("secret"));
    assert_eq!(
        std::fs::read(&catalog).unwrap(),
        before,
        "refusal writes nothing"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
