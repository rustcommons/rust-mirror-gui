//! Advisory payload regressions with the product's actual serde_json features.
//! raw_value is deliberately NOT enabled just for a test.
use rust_mirror_gui::{job, protocol::Event, settings};

// RUSTSEC-2026-0650's payload, unchanged apart from the function name.
fn nested_raw_value(layers: usize) -> String {
    let mut nested = "1".to_string();
    for _ in 0..layers {
        let text = format!("{}{nested}{}", "[".repeat(120), "]".repeat(120))
            .replace('\\', "\\u005c")
            .replace('"', "\\u0022");
        nested = format!(r#"{{"$serde_json::private::RawValue":"{text}"}}"#);
    }
    nested
}

#[test]
fn nested_raw_value_stays_data_in_worker_events() {
    for layers in [2, 400] {
        let payload = nested_raw_value(layers);
        let line = format!(r#"{{"type":"result","ok":true,"report":{payload}}}"#);
        let check = |event| match event {
            Event::Result(outcome) => {
                let report = outcome.report.unwrap();
                // The reserved-looking key is ordinary data, not reparsed JSON.
                assert!(report["$serde_json::private::RawValue"].is_string());
                assert_eq!(report.as_object().unwrap().len(), 1);
            }
            event => panic!("unexpected event: {event:?}"),
        };
        check(Event::parse(&line));
        let mut count = 0;
        assert_eq!(
            job::read_events(
                line.as_bytes(),
                rust_mirror_gui::protocol::MAX_LINE,
                |event| {
                    count += 1;
                    check(event);
                    true
                }
            ),
            job::ReadEnd::Eof
        );
        assert_eq!(count, 1);
        // Typed settings ignore this unknown field without interpreting it.
        assert_eq!(
            settings::from_bytes(payload.as_bytes()),
            settings::from_bytes(b"{}")
        );
    }
}

#[test]
fn nested_raw_value_stays_data_in_engine_metadata_warnings() {
    use rust_mirror::crates::mirror::{Cohort, FrozenPlan};
    let fixture = include_str!("fixtures/layout/crate-preview.jsonl");
    let Event::Result(outcome) = Event::parse(fixture.lines().last().unwrap()) else {
        panic!("fixture must end with a result");
    };
    let mut plan: FrozenPlan =
        serde_json::from_value(outcome.report.unwrap()["preview"].clone()).unwrap();
    let mut old = plan.versions[0].clone();
    // metadata_warnings is a presentation accessor, not plan validation. Only
    // name/version and index_line are used here; no fake plan is ever applied.
    old.index_line = nested_raw_value(2);
    plan.versions[0].index_line = nested_raw_value(400);
    plan.cohorts = vec![Cohort {
        schema: plan.schema,
        catalog: plan.catalog.clone(),
        observed_at: plan.observed_at,
        roots: vec![],
        versions: vec![old],
        witnesses: vec![],
        observations: vec![],
        warnings: vec![],
        index_warnings: vec![],
    }];
    let warnings = plan.metadata_warnings();
    assert_eq!(warnings.len(), 1);
    assert_eq!(warnings[0].fields, ["$serde_json::private::RawValue"]);
}
