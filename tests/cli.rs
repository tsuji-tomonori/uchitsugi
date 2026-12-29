use serde_json::{json, Value};
use std::{
    io::Write,
    process::{Command, Stdio},
};

const EXE: &str = env!("CARGO_BIN_EXE_uchitsugi");

#[test]
fn trace_and_plain_replay_are_the_same_engine() {
    let run = |args: &[&str]| {
        let result = Command::new(EXE).args(args).output().unwrap();
        assert!(result.status.success() && result.stderr.is_empty());
        String::from_utf8(result.stdout).unwrap()
    };
    let trace = run(&["--trace", "lambdades3ni"]);
    let lines = trace.lines().collect::<Vec<_>>();
    assert_eq!(lines.len(), 13);
    assert_eq!(lines[5], "lambda\tAWS Lambda");
    assert_eq!(lines[12], "確定\tAWS LambdaでAmazon S3に");
    assert_eq!(run(&["--short", "lambdades3ni"]).trim_end(), "LambdaでS3に");
    assert_eq!(run(&["--no-fix", "Lamdba"]).trim_end(), "Lamdba");
    assert_eq!(
        run(&["--context", "shell", "aws lambda list-functions"]).trim_end(),
        "aws lambda list-functions"
    );
}

#[test]
fn json_reply_per_event_and_no_secret_in_outputs() {
    let mut child = Command::new(EXE)
        .arg("--json")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let send = |pipe: &mut std::process::ChildStdin, v: Value| writeln!(pipe, "{v}").unwrap();
    send(&mut input, json!({"op":"focus","context":"protected"}));
    let dummy = "DO_NOT_ECHO_Dummy";
    for c in dummy.chars() {
        send(&mut input, json!({"op":"key","key":c}));
    }
    writeln!(input, "{{bad:{dummy}").unwrap();
    send(&mut input, json!({"op":"focus","context":"prose"}));
    for c in "lambda".chars() {
        send(&mut input, json!({"op":"key","key":c}));
    }
    send(&mut input, json!({"op":"key","key":"Enter"}));
    send(&mut input, json!({"op":"key","key":"Enter"}));
    drop(input);
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success() && result.stderr.is_empty());
    let stdout = String::from_utf8(result.stdout).unwrap();
    assert!(!stdout.contains(dummy));
    let records = stdout
        .lines()
        .map(|s| serde_json::from_str::<Value>(s).unwrap())
        .collect::<Vec<_>>();
    let n = 1 + dummy.len();
    assert_eq!(records.len(), n + 10);
    for record in &records[..n] {
        assert_eq!(record["raw"], "");
        assert_eq!(record["preedit"], "");
        assert_eq!(record["segments"], json!([]));
        assert!(record["commit"].is_null() && record["handled"] == false);
    }
    assert_eq!(records[n], json!({"error":"invalid_event"}));
    assert_eq!(records[n + 7]["preedit"], "AWS Lambda");
    assert_eq!(records[n + 8]["commit"], "AWS Lambda");
    assert_eq!(records[n + 9]["handled"], false);
    assert!(records[n + 9]["commit"].is_null());
}
