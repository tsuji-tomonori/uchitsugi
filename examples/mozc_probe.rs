//! One fixed, synthetic reading for Mozc's test-only converter_main.
//! This example is never invoked by the engine, the CLI or the desktop hosts.
use std::{
    env, fs,
    io::{self, Write},
    path::PathBuf,
    process::{Command, ExitCode, Stdio},
};
use uchitsugi::{KanaKanji, Session};

struct Mozc {
    executable: PathBuf,
    data: Option<PathBuf>,
    profile: PathBuf,
}

fn first_candidates(output: &str, kana: &str) -> Option<String> {
    let mut reading = String::new();
    let mut text = String::new();
    let mut lines = output.lines();
    while let Some(line) = lines.next() {
        if line.starts_with("---------- Segment ") {
            reading.push_str(lines.next()?);
            let (_, first) = lines.next()?.strip_prefix("  0/")?.split_once(' ')?;
            if first.is_empty() {
                return None;
            }
            text.push_str(first);
        }
    }
    (reading == kana && !text.is_empty()).then_some(text)
}

impl Mozc {
    fn probe(&self, kana: &str) -> io::Result<Option<String>> {
        let mut program = Command::new(&self.executable);
        program
            .arg("--engine_name=oss")
            .arg("--max_candidates_to_show=1")
            .arg(format!("--user_profile_dir={}", self.profile.display()));
        if let Some(path) = &self.data {
            program.arg(format!("--engine_data_path={}", path.display()));
        }
        let mut child = program
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        writeln!(child.stdin.take().unwrap(), "startconversion {kana}")?;
        let result = child.wait_with_output()?;
        if !result.status.success() {
            return Err(io::Error::other("Mozc が異常終了しました"));
        }
        Ok(first_candidates(
            &String::from_utf8_lossy(&result.stdout),
            kana,
        ))
    }
}

impl KanaKanji for Mozc {
    fn convert(&self, kana: &str) -> Option<String> {
        match self.probe(kana) {
            Ok(value) => value,
            Err(err) => {
                eprintln!("{} を実行できません ({err})", self.executable.display());
                None
            }
        }
    }
}

fn main() -> ExitCode {
    let mut s = Session::default();
    for c in "kyouhaiitenkidesu.".chars() {
        s.key(c);
    }
    let readings = s.state().readings();
    assert_eq!(readings.len(), 1);
    let span = &readings[0];
    assert_eq!(span.kana, "きょうはいいてんきです");
    println!(
        "合成例の読み {} ／ 辞書単体 {}",
        span.kana,
        s.state().preedit
    );
    let mut args = env::args_os().skip(1);
    let mozc = Mozc {
        executable: args
            .next()
            .map(PathBuf::from)
            .unwrap_or_else(|| "converter_main".into()),
        data: args.next().map(PathBuf::from),
        profile: env::temp_dir().join(format!("uchitsugi-mozc-probe-{}", std::process::id())),
    };
    if let Err(err) = fs::create_dir(&mozc.profile) {
        eprintln!("一時プロファイルを作成できません ({err})");
        return ExitCode::FAILURE;
    }
    let result = mozc.convert(&span.kana);
    if let Err(err) = fs::remove_dir_all(&mozc.profile) {
        eprintln!("合成例用の一時プロファイルを削除できません ({err})");
        return ExitCode::FAILURE;
    }
    if let Some(result) = result {
        let reply = s.accept_japanese(span, &result);
        if reply.handled {
            println!("Mozc の第1候補を選択後 {}", reply.state.preedit);
            return ExitCode::SUCCESS;
        }
    }
    eprintln!("Mozc の応答を確認できません。辞書の結果を維持します。");
    ExitCode::FAILURE
}

#[test]
fn parse_synthetic_output() {
    let answer = "header\n---------- Segment 0/2 [FREE] ----------\nかいぎ\n  0/2 会議\n       cost: 0\n---------- Segment 1/2 [FREE] ----------\nです\n  0/1 です\n";
    assert_eq!(
        first_candidates(answer, "かいぎです").as_deref(),
        Some("会議です")
    );
    assert_eq!(first_candidates(answer, "きょう"), None);
    assert_eq!(first_candidates("", "きょう"), None);
}
