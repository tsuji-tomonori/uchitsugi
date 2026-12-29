use uchitsugi::{Event, Session};

fn type_keys(s: &mut Session, keys: &str) {
    for key in keys.chars() {
        let r = s.key(key);
        assert!(r.handled && r.commit.is_none());
    }
}

#[test]
fn k01_live_trace() {
    let mut s = Session::default();
    let mut raw = String::new();
    for key in "lambdades3nifairuwohozonsuru".chars() {
        raw.push(key);
        let r = s.key(key);
        let view = r.state;
        println!("{} => {}", view.raw, view.preedit);
        assert_eq!(view.raw, raw);
        assert!(!view.preedit.is_empty() && r.commit.is_none() && r.handled);
        assert_eq!(view.revision, raw.len() as u64);
        let mut at = 0;
        let mut text = String::new();
        for item in &view.segments {
            assert_eq!(item.start, at);
            assert!(item.end > at);
            assert!(item.choices.iter().any(|c| c == &raw[at..item.end]));
            text.push_str(item.text());
            at = item.end;
        }
        assert_eq!(at, raw.len());
        assert_eq!(view.preedit, text);
        match raw.as_str() {
            "lamb" => assert_eq!(text, "lamb"),
            "lambda" => assert_eq!(text, "AWS Lambda"),
            "lambdade" => assert_eq!(text, "AWS Lambdaで"),
            "lambdades3" => assert_eq!(text, "AWS LambdaでAmazon S3"),
            "lambdades3ni" => assert_eq!(text, "AWS LambdaでAmazon S3に"),
            _ => {}
        }
    }
    assert_eq!(
        s.key("Enter").commit.as_deref(),
        Some("AWS LambdaでAmazon S3にファイルを保存する")
    );
    assert!(s.state().raw.is_empty());
    assert!(s.key("Enter").commit.is_none());
}

#[test]
fn k02_backspace_one_key() {
    let mut s = Session::default();
    type_keys(&mut s, "lambdade");
    assert_eq!(s.key("Backspace").state.raw, "lambdad");
    assert_eq!(s.state().preedit, "AWS Lambdad");
    assert_eq!(s.key("e").state.preedit, "AWS Lambdaで");
}

#[test]
fn k03_lock_and_release() {
    let mut s = Session::default();
    type_keys(&mut s, "lambda");
    let raw = s.state().segments[0]
        .choices
        .iter()
        .position(|v| v == "lambda")
        .unwrap();
    s.apply(Event::Choose {
        revision: s.state().revision,
        segment: 0,
        choice: raw,
    });
    type_keys(&mut s, "de");
    assert_eq!(s.state().preedit, "lambdaで");
    s.apply(Event::Unlock {
        revision: s.state().revision,
        segment: 0,
    });
    assert_eq!(s.state().preedit, "AWS Lambdaで");
}

#[test]
fn k04_raw_roundtrip() {
    let mut s = Session::default();
    type_keys(&mut s, "lamdba");
    for _ in 0..16 {
        assert_eq!(s.key("F10").state.preedit, "lamdba");
        assert_eq!(s.key("F10").state.preedit, "AWS Lambda");
        assert_eq!(s.state().raw, "lamdba");
    }
}

#[test]
fn incomplete_term_waits_for_more_keys_or_commit() {
    let mut s = Session::default();
    type_keys(&mut s, "DynamoD");
    assert_eq!(s.state().preedit, "DynamoD");
    assert!(s.state().segments[0]
        .choices
        .contains(&"Amazon DynamoDB".to_owned()));
    assert_eq!(s.key("B").state.preedit, "Amazon DynamoDB");
    assert_eq!(s.key("Backspace").state.preedit, "DynamoD");
    assert_eq!(s.key("Enter").commit.unwrap(), "Amazon DynamoDB");
}

#[test]
fn explicitly_typed_brand_requires_selection() {
    let mut s = Session::default();
    type_keys(&mut s, "AWS CloudFront");
    assert_eq!(s.state().preedit, "AWS CloudFront");
    s.apply(Event::Choose {
        revision: s.state().revision,
        segment: 0,
        choice: 1,
    });
    assert_eq!(s.key("Enter").commit.unwrap(), "Amazon CloudFront");
}

#[test]
fn locked_technical_word_supplies_context_to_the_next_particle() {
    for (suffix, end) in [("no", "の"), ("to", "と"), ("wa", "は")] {
        let mut s = Session::default();
        type_keys(&mut s, "lambda");
        s.apply(Event::Choose {
            revision: s.state().revision,
            segment: 0,
            choice: 2,
        });
        type_keys(&mut s, suffix);
        assert_eq!(s.state().preedit, format!("lambda{end}"));
    }
}
