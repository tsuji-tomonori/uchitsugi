use uchitsugi::Session;

fn convert(input: &str) -> String {
    let mut session = Session::default();
    for (i, key) in input.char_indices() {
        let reply = session.key(key);
        assert!(reply.handled && reply.commit.is_none());
        assert_eq!(reply.state.raw, input[..=i]);
    }
    session.key("Enter").commit.unwrap()
}

#[test]
fn course_vocabulary_in_prose() {
    for (input, expected) in [
        ("handoutainokairo", "半導体の回路"),
        ("2shinsuuto16shinsuu", "2進数と16進数"),
        ("chuushoukoubungiwotsukuru.", "抽象構文木を作る。"),
        ("habayuusenntannsaku", "幅優先探索"),
        ("keisanryouwokakuninsuru.", "計算量を確認する。"),
        ("hasshukansuuwotsukau", "ハッシュ関数を使う"),
        ("jittokonpairu", "JITコンパイル"),
        ("ketsugoudotogyoushuudo", "結合度と凝集度"),
        ("fukusouseigyo", "輻輳制御"),
        ("tcpipmoderu", "TCP/IPモデル"),
        ("kikaigakushuunomoderu", "機械学習のモデル"),
        ("koubaikoukahou", "勾配降下法"),
        ("domukoushin", "DOM更新"),
        ("kakansokusei", "可観測性"),
        ("bunsanshisutemunosekkei", "分散システムの設計"),
    ] {
        assert_eq!(convert(input), expected, "{input}");
    }
}

#[test]
fn identifiers_and_case_sensitive_terms_keep_their_spelling() {
    for input in [
        "AS",
        "as",
        "AND",
        "and",
        "OR",
        "or",
        "Low",
        "High",
        "Key",
        "value",
        "Value",
        "int",
        "string",
        "bool",
        "slice",
        "map",
        "struct",
        "append",
        "type",
        "len",
        "AS_PATH",
        "trace_id",
        "trace_id_value",
        "x.trace_id",
        "AS_PATH/index.js",
        "async/await",
        "fetch",
        "GET",
        "POST",
        "DELETE",
        "POST /api/v1",
        "Please use HTTP/2 and set the trace_id.",
    ] {
        assert_eq!(convert(input), input, "{input}");
    }
}
