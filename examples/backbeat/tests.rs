use super::*;

fn apply(text: &str, source: &str) -> Result<(String, Json)> {
    project(text, "lead", &Program::compile(source).unwrap())
}

const FIXTURE: &str = r#"{
  "schema":2, "bars":2, "meter":[4,4], "timing":[{"bar":1,"meter":[7,8],"tempo_us":470000}],
  "seed":18446744073709551615,"gain":1.25000e-1,
  "tracks":[{"name":"lead","notes":[
    {"tick":239,"velocity":99,"duration":4000,"glide_cents":11},
    {"tick":240,"velocity": 100, "duration":13},
    {"tick":3839,"velocity":90,"duration":350},
    {"tick":3840,"velocity":70},
    {"tick":4049,"velocity":66},
    {"tick":4050,"velocity":65},
    {"tick":7199,"velocity":40}]},
    {"name":"🥁","notes":[{"tick":240,"velocity":99}]}]
}"#;

#[test]
fn retains_every_other_byte_across_meters_and_velocity_widths() {
    let (out, r) = apply(FIXTURE, include_str!("pulse.ti")).unwrap();
    let expected = FIXTURE
        .replacen(":99,", ":107,", 1)
        .replace(": 100,", ": 96,")
        .replace(":90,", ":62,")
        .replace(":70}", ":78}")
        .replace(":66}", ":74}")
        .replace(":65}", ":61}")
        .replace(":40}", ":12}");
    assert_eq!(out, expected);
    assert_eq!(r["changed"], 7);
    assert_eq!(r["first"]["trace"]["step"], 0);
    assert_eq!(r["onsets"][0], 3);
    assert_eq!(r["onsets"][1], 2);
    assert_eq!(r["onsets"][15], 2);
}

#[test]
fn distinct_programs_can_be_identical_for_a_particular_track() {
    let sparse = FIXTURE.replace("3839", "380").replace("7199", "6100");
    let (flat, _) = apply(&sparse, include_str!("flat.ti")).unwrap();
    let (ghost, r) = apply(&sparse, include_str!("ghost.ti")).unwrap();
    assert_eq!(flat, sparse);
    assert_eq!(ghost, flat);
    assert_eq!(r["unused_nonzero_steps"], json!([15]));
    assert!(r["first"].is_null());
    assert_eq!(
        apply(FIXTURE, include_str!("ghost.ti")).unwrap().1["changed"],
        2
    );
}

#[test]
fn rejects_bad_targets_clipping_and_malformed_clocks() {
    for program in ["main = false", "main = -127", "main = 28", "main = -40"] {
        assert!(apply(FIXTURE, program).is_err());
    }
    for broken in [
        FIXTURE.replace("lead", "not_lead"),
        FIXTURE.replace("🥁", "lead"),
        FIXTURE.replace("[7,8]", "[7,0]"),
        FIXTURE.replace("7199", "7200"),
        FIXTURE.replace("\"bar\":1", "\"bar\":0"),
        FIXTURE.replace("\"schema\":2", "\"schema\":1"),
        FIXTURE.replace("\"schema\":2", "\"schema\":3"),
    ] {
        assert!(apply(&broken, "main = 0").is_err());
    }
}

#[test]
fn proportional_bins_use_the_onset_across_all_supported_meters() {
    // 3/16 gives 720 ticks and 45 ticks per bin. 1/16 gives 15.
    for unit in [2, 4, 8, 16] {
        for beats in 1..=12 {
            let ticks = beats * 3840 / unit;
            let notes: Vec<_> = (0..16)
                .flat_map(|i| [i * ticks / 16, (i + 1) * ticks / 16 - 1])
                .map(|tick| json!({"tick":tick,"velocity":60}))
                .collect();
            let input = json!({"schema":1,"bars":1,"meter":[beats,unit],
                "tracks":[{"name":"lead","notes":notes}]})
            .to_string();
            let (out, r) = apply(&input, "main = step").unwrap();
            assert_eq!(
                r["onsets"],
                json!([2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2])
            );
            let score: Json = serde_json::from_str(&out).unwrap();
            for i in 0..32 {
                assert_eq!(score["tracks"][0]["notes"][i]["velocity"], 60 + i / 2);
            }
        }
    }
}
