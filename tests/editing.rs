use uchitsugi::{grapheme_boundaries, Context, Event, Kind, Options, Session};

fn type_keys(s: &mut Session, keys: &str) {
    for c in keys.chars() {
        let r = s.key(c);
        assert!(r.handled && !r.cancelled && r.commit.is_none());
    }
}

#[test]
fn k05_insert_replace_and_cancel() {
    let mut s = Session::default();
    type_keys(&mut s, "lambdas3ni");
    s.apply(Event::Select {
        anchor: 6,
        cursor: 6,
    });
    type_keys(&mut s, "de");
    assert_eq!(s.state().preedit, "AWS LambdaでAmazon S3に");
    s.apply(Event::SelectDisplay {
        anchor: 20,
        cursor: 11,
    });
    assert_eq!((s.state().anchor, s.state().cursor), (10, 8));
    type_keys(&mut s, "eks");
    assert_eq!(s.state().preedit, "AWS LambdaでAmazon EKSに");
    assert!(
        !s.apply(Event::Select {
            anchor: 1,
            cursor: usize::MAX
        })
        .handled
    );
    assert!(s.key("Escape").cancelled);
    assert!(s.state().preedit.is_empty() && s.state().raw.is_empty());
    assert_eq!(grapheme_boundaries("左👩🏽‍💻e\u{301}右"), vec![0, 1, 8, 10, 11]);
}

#[test]
fn k05_locks_move_with_the_edits() {
    let mut s = Session::default();
    type_keys(&mut s, "lambdades3");
    s.apply(Event::Choose {
        revision: s.state().revision,
        segment: 2,
        choice: 2,
    });
    s.key("Home");
    type_keys(&mut s, "kyouha");
    assert_eq!(s.state().preedit, "今日はAWS Lambdaでs3");
    assert_eq!(s.state().segments.last().unwrap().start, 14);
    s.apply(Event::Select {
        anchor: 6,
        cursor: 12,
    });
    type_keys(&mut s, "python");
    assert_eq!(s.state().preedit, "今日はPythonでs3");
    s.key("End");
    s.key("Backspace");
    assert!(s.state().segments.iter().all(|span| !span.locked));
    s.key("3");
    assert_eq!(s.state().preedit, "今日はPythonでAmazon S3");
}

#[test]
fn k06_late_candidate_and_repeat_enter() {
    let mut s = Session::default();
    type_keys(&mut s, "kanji");
    let revision = s.state().revision;
    let request = s.state().readings().pop().unwrap();
    let old = Event::Choose {
        revision,
        segment: 0,
        choice: 1,
    };
    type_keys(&mut s, "ni");
    assert!(!s.apply(old.clone()).handled);
    assert!(!s.accept_japanese(&request, "感じ").handled);
    let first = s.key("Enter");
    assert!(first.handled && first.commit.as_deref() == Some("漢字に"));
    let second = s.key("Enter");
    assert!(!second.handled && second.commit.is_none());
    assert!(!s.apply(old.clone()).handled);
    type_keys(&mut s, "kanji");
    assert_eq!(s.apply(Event::Blur).commit.as_deref(), Some("漢字"));
    assert!(s.apply(Event::Blur).commit.is_none());
    assert!(!s.key("a").handled);
    s.apply(Event::Focus {
        context: Context::Prose,
    });
    type_keys(&mut s, "kanji");
    assert!(!s.apply(old).handled);
    assert!(!s.accept_japanese(&request, "感じ").handled);
    assert_eq!(s.state().preedit, "漢字");
}

#[test]
fn k07_protected_context_discards_everything_before_processing() {
    let mut s = Session::default();
    for context in [Context::Protected, Context::Excluded] {
        s.apply(Event::Focus {
            context: Context::Prose,
        });
        type_keys(&mut s, "s3ni");
        let rev = s.state().revision;
        let r = s.apply(Event::Focus { context });
        assert!(r.cancelled && r.commit.is_none());
        let initial = serde_json::to_string(r.state).unwrap();
        for key in "Dummy!Lamdba#0".chars() {
            let r = s.key(key);
            assert!(!r.handled && r.commit.is_none());
            assert!(r.state.raw.is_empty() && r.state.preedit.is_empty());
            assert!(r.state.segments.is_empty() && r.state.readings().is_empty());
            assert_eq!(serde_json::to_string(r.state).unwrap(), initial);
        }
        assert!(
            !s.apply(Event::Choose {
                revision: rev,
                segment: 0,
                choice: 1
            })
            .handled
        );
        assert!(!s.key("Enter").handled);
    }
    for context in [Context::Prose, Context::Code, Context::Shell] {
        let mut s = Session::new(
            context,
            Options {
                raw: context == Context::Prose,
                ..Options::default()
            },
        );
        type_keys(&mut s, "lamdbadedyanmodb");
        assert!(s.state().readings().is_empty());
        assert_eq!(s.key("Enter").commit.unwrap(), "lamdbadedyanmodb");
    }
}

#[test]
fn k08_shortcut_paste_and_long_repeat() {
    let mut s = Session::default();
    type_keys(&mut s, "lambda");
    let before = s.state().revision;
    for k in [
        "Ctrl+C", "Ctrl+Z", "Cmd+V", "Tab", "Alt+F4", "🚀", "ab", "\n",
    ] {
        assert!(!s.key(k).handled);
    }
    assert_eq!(s.state().revision, before);
    let r = s.apply(Event::Paste);
    assert!(!r.handled);
    assert_eq!(r.commit.as_deref(), Some("AWS Lambda"));
    assert!(r.state.raw.is_empty());
    let pasted = "Lamdba + DyanmoDB / 🐈";
    let mut document = r.commit.unwrap() + pasted;
    let raw = "lambdades3ni".repeat(52);
    type_keys(&mut s, &raw);
    assert_eq!(s.state().raw, raw);
    assert_eq!(s.key("F10").state.preedit, raw);
    s.key("F10");
    document.push_str(&s.key("Enter").commit.unwrap());
    assert_eq!(
        document,
        format!("AWS Lambda{pasted}{}", "AWS LambdaでAmazon S3に".repeat(52))
    );
}

#[test]
fn local_kana_converter_never_sees_protected_or_locked_input() {
    let mut s = Session::default();
    type_keys(&mut s, "lambdade`DyanmoDB`wotsukau");
    let readings = s.state().readings();
    assert_eq!(
        readings.iter().map(|r| r.kana.as_str()).collect::<Vec<_>>(),
        ["で", "をつかう"]
    );
    assert!(!s.accept_japanese(&readings[1], "\n").handled);
    assert!(s.accept_japanese(&readings[1], "を使う").handled);
    assert_eq!(s.state().readings().len(), 1);
    assert_eq!(s.state().preedit, "AWS Lambdaで`DyanmoDB`を使う");
    assert!(s.state().segments.iter().any(|s| s.kind == Kind::Protected));
    s.key("F10");
    assert!(s.state().readings().is_empty());
}

#[test]
fn generated_edits_follow_an_independent_ascii_buffer() {
    // Reproducible, bounded walks. Exercise deletions on both sides of a
    // selection and pin invalidation without consulting the conversion result.
    let mut seed = 13_u32;
    let mut random = |n: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed as usize >> 8) % n
    };
    let alphabet = b"lambda39Dde-.,EKS' `_@:/";
    let mut s = Session::default();
    let mut expected = String::new();
    let (mut anchor, mut cursor) = (0usize, 0usize);
    for _ in 0..4000 {
        let (a, b) = (anchor.min(cursor), anchor.max(cursor));
        match random(17) {
            0 => {
                anchor = random(expected.len() + 1);
                cursor = random(expected.len() + 1);
                s.apply(Event::Select { anchor, cursor });
            }
            1 | 2 => {
                let back = random(2) == 0;
                let (i, j) = if a != b {
                    (a, b)
                } else if back {
                    (a.saturating_sub(1), b)
                } else {
                    (a, (b + 1).min(expected.len()))
                };
                expected.replace_range(i..j, "");
                anchor = i;
                cursor = i;
                s.key(if back { "Backspace" } else { "Delete" });
            }
            3 => {
                s.key("F10");
            }
            4 => {
                if !s.state().segments.is_empty() {
                    let index = random(s.state().segments.len());
                    let num = s.state().segments[index].choices.len();
                    s.apply(Event::Choose {
                        revision: s.state().revision,
                        segment: index,
                        choice: random(num),
                    });
                }
            }
            5 => {
                let result = s.key("Escape");
                assert_eq!(result.cancelled, !expected.is_empty());
                expected.clear();
                anchor = 0;
                cursor = 0;
            }
            _ => {
                let c = alphabet[random(alphabet.len())] as char;
                expected.replace_range(a..b, &c.to_string());
                anchor = a + 1;
                cursor = a + 1;
                s.key(c);
            }
        }
        let state = s.state();
        assert_eq!(state.raw, expected);
        assert_eq!((state.anchor, state.cursor), (anchor, cursor));
        if state.options.raw {
            assert_eq!(state.preedit, expected);
        }
        let mut key_pos = 0;
        let mut display = String::new();
        for item in &state.segments {
            assert_eq!(item.start, key_pos);
            assert!(item
                .choices
                .iter()
                .any(|c| c == &expected[item.start..item.end]));
            key_pos = item.end;
            assert_eq!(item.display_start, display.encode_utf16().count());
            display.push_str(item.text());
            assert_eq!(item.display_end, display.encode_utf16().count());
        }
        assert_eq!(key_pos, expected.len());
        assert_eq!(state.preedit, display);
    }
}

#[test]
fn punctuation_survives_selected_local_conversion() {
    for (key, suffix) in [(".", "。"), (",", "、"), ("?", "？"), ("!", "！")] {
        let mut s = Session::default();
        type_keys(&mut s, "kyouhaiitenkidesu");
        s.key(key);
        let span = s.state().readings().remove(0);
        assert_eq!(span.kana, "きょうはいいてんきです");
        let reply = s.accept_japanese(&span, "今日は良い天気です");
        assert!(reply.handled);
        let expected = format!("今日は良い天気です{suffix}");
        assert_eq!(reply.state.preedit, expected);
        assert_eq!(s.key("Enter").commit.unwrap(), expected);
    }
}
