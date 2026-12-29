//! Exercise real pipes and the process exit contract.
use rusty_titan::{MAX_BYTES, Program};
use serde_json::{Value, json};
use std::io::Write;
use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_titan");
const MOON: &str = include_str!("../examples/moon.ti");

fn session(requests: &[String]) -> Vec<Value> {
    let mut child = Command::new(BIN)
        .args(["serve", "examples/moon.ti"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    for frame in requests {
        writeln!(input, "{frame}").unwrap();
    }
    drop(input);
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let replies: Vec<_> = out
        .stdout
        .split(|&b| b == b'\n')
        .filter(|s| !s.is_empty())
        .map(|line| serde_json::from_slice::<Value>(line).unwrap())
        .collect();
    assert_eq!(replies.len(), requests.len());
    replies
}

#[test]
fn trials_are_order_independent_and_recover_from_bad_frames() {
    let p = Program::compile(MOON).unwrap();
    let attempt =
        |source: &str| json!({"op":"try","id":9,"base":p.revision(),"source":source}).to_string();
    let a = attempt("main = 4 % step");
    let b = attempt(include_str!("../examples/waltz.ti"));
    let run = json!({"op":"run","id":1}).to_string();
    let replies = session(&[
        run.clone(),
        "{".into(),
        "x".repeat(409601),
        json!({"op":"run","id":1,"extra":true}).to_string(),
        json!({"op":"try","id":2,"base":"expired","source":"main = 0"}).to_string(),
        a.clone(),
        b.clone(),
        a.clone(),
        run.clone(),
    ]);
    for (r, code) in replies[1..6]
        .iter()
        .zip(["request", "frame", "request", "stale", "zero"])
    {
        assert_eq!(r["ok"], false);
        assert_eq!(r["error"]["code"], code);
    }
    assert_eq!(replies[0]["result"], json!(p.output()));
    assert_eq!(replies[0], replies[8]);
    assert_eq!(replies[5], replies[7]);
    assert_eq!(replies[6]["result"]["witness"]["step"], 3);
    assert_eq!(replies[6]["id"], 9);
    assert_eq!(replies[6]["v"], 1);
    assert_eq!(
        session(&[b, a, run]),
        [replies[6].clone(), replies[5].clone(), replies[0].clone()]
    );
}

#[test]
fn file_limit_precedes_utf8_decoding() {
    let path = std::env::temp_dir().join(format!("rusty-titan-{}-limit.ti", std::process::id()));
    let source = format!("main = 0\n{}🤠", "#".repeat(MAX_BYTES - 10));
    let mut file = std::fs::File::create_new(&path).unwrap();
    file.write_all(source.as_bytes()).unwrap();
    let check = Command::new(BIN).arg("check").arg(&path).output().unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(check.status.code(), Some(1));
    let reply: Value = serde_json::from_slice(&check.stdout).unwrap();
    assert_eq!(
        reply["error"],
        json!(Program::compile(&source).unwrap_err())
    );
}

#[cfg(unix)]
#[test]
fn bad_path_bytes_are_reported() {
    use std::os::unix::ffi::OsStrExt;
    let out = Command::new(BIN)
        .arg("check")
        .arg(std::ffi::OsStr::from_bytes(&[255]))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let reply: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(reply["error"]["code"], "usage");
}

#[test]
fn explanations_are_scoped_to_a_single_observation() {
    let why =
        |name: &str, step: usize| json!({"id":42,"op":"why","name":name,"step":step}).to_string();
    let replies = session(&[
        why("bongo", 0),
        why("main", 16),
        why("main", 3),
        why("period", 0),
    ]);
    assert_eq!(replies[0]["error"]["code"], "unknown");
    assert_eq!(replies[1]["error"]["code"], "step");
    let rows = replies[2]["result"]["rows"].as_array().unwrap();
    assert_eq!(
        rows.iter()
            .map(|r| r["name"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["period", "phase", "kick", "main"]
    );
    assert_eq!(rows[1]["value"], 3);
    assert_eq!(rows[3]["value"], false);
    assert_eq!(replies[3]["result"]["rows"].as_array().unwrap().len(), 1);
}
