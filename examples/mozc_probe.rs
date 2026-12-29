//! Fixed synthetic readings for Mozc's test-only converter_main.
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
        if let Some(path) = &self.data {
            program.arg(format!("--engine_data_path={}", path.display()));
        } else {
            // The pinned converter resolves both paths from its working
            // directory, even if launched by absolute path. Bazel normally
            // places them under converter_main.runfiles/_main/.
            let mut runfiles = self.executable.as_os_str().to_owned();
            runfiles.push(".runfiles");
            if let Ok(entries) = fs::read_dir(runfiles) {
                for root in entries.flatten().map(|item| item.path()) {
                    if root.join("data_manager/oss/mozc.data").is_file()
                        && root.join("data/dictionary_oss/id.def").is_file()
                    {
                        program = Command::new(self.executable.canonicalize()?);
                        program.current_dir(root);
                        break;
                    }
                }
            }
        }
        program
            .arg("--engine_name=oss")
            .arg("--max_candidates_to_show=1")
            .arg(format!("--user_profile_dir={}", self.profile.display()));
        let mut child = program
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        writeln!(child.stdin.take().unwrap(), "startconversion {kana}")?;
        let result = child.wait_with_output()?;
        if !result.status.success() {
            return Err(io::Error::other(format!(
                "Mozc が異常終了しました ({})",
                result.status
            )));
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

// Only fixed public test cases ever reach the external debug program. The IME
// does not link this module. A fresh process prevents cross-sentence history.
fn compare(mozc: Option<&Mozc>) -> io::Result<()> {
    let mut groups = std::collections::BTreeMap::<&str, [usize; 3]>::new();
    let mut ids = std::collections::HashSet::new();
    for row in include_str!("../tests/japanese.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let columns: Vec<_> = row.split('\t').collect();
        let [id, keys, kana, expected] = columns[..] else {
            panic!("比較データは4列で指定してください");
        };
        assert!(ids.insert(id));
        let group = id.split_once('-').unwrap().0;
        let mut session = Session::default();
        for k in keys.chars() {
            let reply = session.key(k);
            assert!(reply.handled && reply.commit.is_none(), "{id}");
        }
        let ours = session.key("Enter").commit.unwrap();
        let reference = if let Some(converter) = mozc {
            Some(
                converter
                    .probe(kana)?
                    .ok_or_else(|| io::Error::other(format!("{id} Mozc の応答を検証できません")))?,
            )
        } else {
            None
        };
        let hit = ours == expected;
        let same = reference.as_deref() == Some(expected);
        if !hit || (reference.is_some() && !same) {
            println!(
                "{id} 期待値 {expected} ／ 打継 {ours} ／ Mozc {}",
                reference.as_deref().unwrap_or("未実施")
            );
        }
        for label in [group, "合計"] {
            let counts = groups.entry(label).or_default();
            counts[0] += usize::from(hit);
            counts[1] += usize::from(same);
            counts[2] += 1;
        }
    }
    assert_eq!(ids.len(), 40);
    for (label, [ours, upstream, total]) in groups {
        let score = if mozc.is_some() {
            format!("{upstream}/{total}")
        } else {
            "未実施".to_string()
        };
        println!("{label} 第1候補の完全一致 打継 {ours}/{total} ／ Mozc {score}");
    }
    Ok(())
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
    let mut args = env::args_os().skip(1).peekable();
    let comparing = args.next_if(|s| s == "--compare").is_some();
    if comparing && args.peek().is_none() {
        compare(None).unwrap();
        return ExitCode::SUCCESS;
    }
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
    let comparison = if comparing && result.is_some() {
        compare(Some(&mozc))
    } else {
        Ok(())
    };
    if let Err(err) = fs::remove_dir_all(&mozc.profile) {
        eprintln!("合成例用の一時プロファイルを削除できません ({err})");
        return ExitCode::FAILURE;
    }
    if let Err(err) = comparison {
        eprintln!("比較失敗 {err}");
        return ExitCode::FAILURE;
    }
    if let Some(result) = result {
        let reply = s.accept_japanese(span, &result);
        if reply.handled && reply.state.preedit == format!("{result}。") {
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
