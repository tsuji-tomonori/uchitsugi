use uchitsugi::Session;

// Keep the original target text, and make every new regression visible.
// A later improvement can close a known miss without changing expectations.
fn verify(data: &str, known: &[&str]) {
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
    assert_eq!(count, 60);
    println!("第1候補 {}/{count}", count - failed.len());
    assert!(failed.iter().all(|id| known.contains(id)), "{failed:?}");
}

#[test]
fn independent_regressions() {
    verify(
        include_str!("validation.tsv"),
        &["JP-208", "TYPO-203", "TYPO-209"],
    );
}

#[test]
fn everyday_office_and_technical_samples() {
    verify(include_str!("workday.tsv"), &["WORK-308"]);
}

#[test]
fn rank_homophones_without_losing_the_alternative() {
    for (input, expected, alternative) in [
        ("shashinwotoru", "写真を撮る", "取る"),
        ("kirokuwotoru", "記録を取る", "撮る"),
        ("gogogoji", "午後五時", "誤字"),
        ("goji", "誤字", "五時"),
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
