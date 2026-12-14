use serde_json::json;

use super::{
    batch_capability, debug_id, derived_debug_id, read_debug_id_from_js, richness, upload_jobs,
    Capability, Job,
};

#[test]
fn derived_debug_id_matches_the_next_pipeline_formula() {
    assert_eq!(
        derived_debug_id(
            "static/chunks/app.js.map",
            br#"{"version":3,"sources":["a.ts"],"names":[],"mappings":"AAAA"}"#
        ),
        "91803551-2f2d-8768-8f70-93bcdef5fc7d"
    );
}

#[test]
fn chunk_debug_id_is_the_last_spec_comment() {
    let js = "a();\n//# debugId=11111111-aaaa\nb();\n//# debugId=22222222-BBBB\n//# debugId=\n";
    assert_eq!(read_debug_id_from_js(js).as_deref(), Some("22222222-BBBB"));
    assert_eq!(read_debug_id_from_js("a();\n//@ debugId=1234\n"), None);
}

#[test]
fn debug_id_prefers_the_chunk_then_the_map_then_the_content() {
    let map = br#"{"debugId":"aaaa-bbbb","mappings":""}"#;
    assert_eq!(
        debug_id("p.map", Some("cccc-dddd".into()), map),
        "cccc-dddd"
    );
    assert_eq!(debug_id("p.map", None, map), "aaaa-bbbb");
    let unsafe_id = br#"{"debugId":"not a uuid"}"#;
    assert_eq!(
        debug_id("p.map", None, unsafe_id),
        derived_debug_id("p.map", unsafe_id)
    );
}

#[test]
fn richness_matches_extract_richness() {
    assert_eq!(
        richness(br#"{"file":"a.js","names":["x"],"sourcesContent":["s"],"mappings":"AAAA"}"#),
        json!({ "hasSourcesContent": true, "hasNames": true, "hasFile": true, "mappingsPresent": true })
    );
    assert_eq!(
        richness(
            br#"{"file":"","sections":[{"map":{"names":["x"],"mappings":"A"}},{"map":null},{"map":{"sourcesContent":["s"]}}]}"#
        ),
        json!({ "hasSourcesContent": true, "hasNames": true, "hasFile": false, "mappingsPresent": true })
    );
    assert_eq!(
        richness(b"not json"),
        json!({ "hasSourcesContent": false, "hasNames": false, "hasFile": false, "mappingsPresent": false })
    );
}

#[test]
fn batch_capability_is_strict() {
    assert_eq!(
        batch_capability(Some(
            &json!({ "version": 1, "compression": "gzip", "maxBodyBytes": 1000, "maxFiles": 2 })
        ))
        .unwrap(),
        Some(Capability {
            gzip: true,
            max_body_bytes: 1000,
            max_files: 2
        })
    );
    assert_eq!(batch_capability(None).unwrap(), None);
    for invalid in [
        json!({ "version": 2, "maxBodyBytes": 1000, "maxFiles": 2 }),
        json!({ "version": 1, "maxBodyBytes": 524289, "maxFiles": 2 }),
        json!({ "version": 1, "maxBodyBytes": 1000, "maxFiles": 33 }),
        json!({ "version": 1, "maxBodyBytes": 1000, "maxFiles": 2, "extra": true }),
    ] {
        assert!(batch_capability(Some(&invalid)).is_err(), "{invalid}");
    }
}

fn shape(jobs: &[Job]) -> Vec<Vec<&str>> {
    jobs.iter()
        .map(|job| match job {
            Job::Single(index) => vec![["a", "b", "c", "d", "e"][*index]],
            Job::Batch(indices) => indices
                .iter()
                .map(|i| ["a", "b", "c", "d", "e"][*i])
                .collect(),
        })
        .collect()
}

#[test]
fn upload_jobs_follow_the_batch_limits() {
    let files: Vec<(&str, Vec<u8>)> = vec![
        ("a", b"1".to_vec()),
        ("b", b"2".to_vec()),
        ("c", Vec::new()),
        ("d", vec![b'x'; 300]),
        ("e", b"3".to_vec()),
    ];
    assert_eq!(
        shape(&upload_jobs(&files, None)),
        vec![vec!["a"], vec!["b"], vec!["c"], vec!["d"], vec!["e"]]
    );
    let capability = Capability {
        gzip: true,
        max_body_bytes: 200,
        max_files: 2,
    };
    assert_eq!(
        shape(&upload_jobs(&files, Some(&capability))),
        vec![vec!["a", "b"], vec!["c"], vec!["d"], vec!["e"]]
    );
}
