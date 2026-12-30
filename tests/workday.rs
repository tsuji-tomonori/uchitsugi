use uchitsugi::{Event, Session};

// Keep the original target text, and make every new regression visible.
// A later improvement can close a known miss without changing expectations.
fn verify(data: &str, total: usize, known: &[&str]) {
    let mut failed = Vec::new();
    let mut count = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let mut fields = line.split('\t');
        let id = fields.next().unwrap();
        let keys = fields.next().unwrap();
        let target = fields.next().unwrap();
        let expected = if target == "=" { keys } else { target };
        assert!(fields.next().is_none());
        let mut editor = Session::default();
        for key in keys.chars() {
            let reply = editor.key(key);
            assert!(reply.handled && reply.commit.is_none());
        }
        let result = editor.key("Enter").commit.unwrap();
        if result != expected {
            println!("未一致 {id} {result} → {expected}");
            failed.push(id);
        }
        count += 1;
    }
    assert_eq!(count, total);
    println!("第1候補 {}/{count}", count - failed.len());
    assert!(failed.iter().all(|id| known.contains(id)), "{failed:?}");
}

#[test]
fn independent_regressions() {
    verify(
        include_str!("validation.tsv"),
        60,
        &["JP-208", "TYPO-203", "TYPO-209"],
    );
}

#[test]
fn everyday_office_and_technical_samples() {
    verify(include_str!("workday.tsv"), 60, &[]);
}

#[test]
fn cloud_engineering_and_english_samples() {
    verify(include_str!("engineering.tsv"), 80, &[]);
}

#[test]
fn aws_pronunciations_and_verbatim_fragments_in_prose() {
    verify(include_str!("operations.tsv"), 60, &[]);
}

#[test]
fn numbers_in_prose_and_technical_literals() {
    verify(include_str!("numbers.tsv"), 60, &[]);
}

#[test]
fn english_nouns_in_japanese_and_in_identifiers() {
    verify(include_str!("mixed.tsv"), 70, &[]);
}

#[test]
fn database_delivery_and_operations_samples() {
    verify(include_str!("development.tsv"), 60, &[]);
}

#[test]
fn cloud_service_names_and_overlapping_commands() {
    verify(include_str!("services.tsv"), 70, &[]);
}

#[test]
fn counter_selection_and_raw_input_can_be_undone() {
    let mut editor = Session::default();
    for key in "12kai".chars() {
        editor.key(key);
    }
    assert_eq!(editor.state().preedit, "12回");
    let revision = editor.state().revision;
    editor.apply(Event::Choose {
        revision,
        segment: 0,
        choice: 1,
    });
    for key in "ni".chars() {
        editor.key(key);
    }
    assert_eq!(editor.state().preedit, "12階に");
    editor.key("F10");
    assert_eq!(editor.state().preedit, "12kaini");
    editor.key("F10");
    editor.key("Backspace");
    editor.key('i');
    let mut unlocked = editor.clone();
    unlocked.apply(Event::Unlock {
        revision: editor.state().revision,
        segment: 0,
    });
    assert_eq!(unlocked.state().preedit, "12回に");
    assert_eq!(editor.key("Enter").commit.as_deref(), Some("12階に"));
}

#[test]
fn rank_homophones_without_losing_the_alternative() {
    for (input, expected, alternative) in [
        ("shashinwotoru", "写真を撮る", "取る"),
        ("kirokuwotoru", "記録を取る", "撮る"),
        ("gogogoji", "午後五時", "誤字"),
        ("goji", "誤字", "五時"),
        ("shiyou", "しよう", "仕様"),
        ("shigotoshiyou.", "仕事しよう。", "仕様"),
        ("awscdknoshiyou", "AWS CDKの仕様", "しよう"),
        ("gkenokousei", "Google Kubernetes Engineの構成", "校正"),
        ("kousei", "校正", "構成"),
        ("genin", "げにん", "下人"),
        ("shougainogenin", "障害の原因", "げにん"),
        ("jitensha", "自転車", "じてんしゃ"),
        ("shashinwo", "写真を", "しゃしん"),
    ] {
        let mut editor = Session::default();
        for key in input.chars() {
            editor.key(key);
        }
        assert!(
            editor
                .state()
                .segments
                .iter()
                .any(|s| s.choices.iter().any(|choice| choice == alternative)),
            "{input}"
        );
        assert_eq!(editor.key("Enter").commit.unwrap(), expected, "{input}");
    }
}

#[test]
fn paired_japanese_samples_keep_both_written_forms() {
    let mut count = 0;
    for line in include_str!("japanese.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
    {
        let fields: Vec<_> = line.split('\t').collect();
        let mut editor = Session::default();
        for c in fields[1].chars() {
            editor.key(c);
        }
        let original = editor.state();
        let committed = editor.clone().key("Enter").commit.unwrap();
        let target = fields[3];
        // Accept only the two known spelling differences, and require the
        // exact requested spelling to remain available in one selection.
        assert_eq!(original.preedit, committed, "{}", fields[0]);
        if committed != target {
            let variant = match fields[0] {
                "JP-405" => target.replace("子供", "子ども"),
                "WORK-409" => target.replace("一度", "いちど"),
                _ => panic!("{} {}", fields[0], original.preedit),
            };
            assert_eq!(original.preedit, variant);
            let matched = original.segments.iter().enumerate().any(|(segment, part)| {
                (1..part.choices.len()).any(|choice| {
                    let mut selected = editor.clone();
                    selected
                        .apply(Event::Choose {
                            revision: original.revision,
                            segment,
                            choice,
                        })
                        .handled
                        && selected.key("Enter").commit.as_deref() == Some(target)
                })
            });
            assert!(matched, "{}", fields[0]);
        } else {
            count += 1;
        }
    }
    assert!(count >= 38);
}

#[test]
fn technical_words_do_not_interrupt_japanese_inflections() {
    for (input, expected) in [
        ("NOR", "NOR"),
        ("NORge-to", "NORゲート"),
        ("nor", "nor"),
        ("norimasu", "乗ります"),
        ("nomimasu", "飲みます"),
        ("kurasuwotsukuru", "クラスを作る"),
        ("yoyakushiteokimashita", "予約しておきました"),
        ("asahayakuokimashita", "朝早く起きました"),
        ("tewofutta", "手を振った"),
        ("amegafutta", "雨が降った"),
        ("uchiawasenoaite", "打ち合わせの相手"),
        ("nichiyoubihaaiteimasuka", "日曜日は空いていますか"),
        ("atarashiifairuwotsukureba", "新しいファイルを作れば"),
    ] {
        let mut editor = Session::default();
        for key in input.chars() {
            editor.key(key);
        }
        assert_eq!(editor.key("Enter").commit.unwrap(), expected, "{input}");
    }
}

#[test]
fn durations_keep_their_boundary_before_go_or_gotoni() {
    for (input, expected) in [
        ("30byougoni", "30秒後に"),
        ("5fungoni", "5分後に"),
        ("5fungotoni", "5分ごとに"),
        ("1jikanngoni", "1時間後に"),
        ("2shuukango", "2週間後"),
        ("31nichigo", "31日後"),
        ("10miribyougo", "10ミリ秒後"),
        ("dai2kinokadai", "第2期の課題"),
        ("EC2no3daimenoinnsutansu", "Amazon EC2の3台目のインスタンス"),
        (
            "S3ni3konofairuwohozonsuru.",
            "Amazon S3に3個のファイルを保存する。",
        ),
    ] {
        let mut editor = Session::default();
        for key in input.chars() {
            editor.key(key);
        }
        assert_eq!(editor.key("Enter").commit.unwrap(), expected, "{input}");
    }
}
