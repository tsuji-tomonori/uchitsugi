use uchitsugi::{Event, Options, Session};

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
        ("chuumonkakuninai", "注文確認AI"),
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
        ("kankyoukouchiku", "環境構築"),
        ("WindowsdeWSL2wotsukau", "WindowsでWSL 2を使う"),
        ("hyoujunshiyou", "標準仕様"),
        ("bunsanshisutemunosekkei", "分散システムの設計"),
    ] {
        assert_eq!(convert(input), expected, "{input}");
    }
}

#[test]
fn identifiers_and_case_sensitive_terms_keep_their_spelling() {
    for input in [
        "aws sso login",
        "aws sso logout --profile example",
        "cdk diff",
        "npx cdk synth",
        "sam build",
        "eksctl get cluster",
        "boto3.client('s3')",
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
        "path",
        "PATH",
        "trace_id",
        "trace_id_value",
        "x.trace_id",
        "lambda-test_handler",
        "aws-lambda_test.js",
        "GKE-Cluster_ID",
        "OCI-Object_Storage",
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

#[test]
fn compact_long_names_in_prose() {
    let names = include_str!("../data/aws-sources.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split('\t').nth(2));
    for name in names {
        let keys = name.to_ascii_lowercase().replace(' ', "");
        assert_eq!(convert(&keys), name, "{keys}");
        assert_eq!(
            convert(&format!("{keys}wotsukau")),
            format!("{name}を使う"),
            "{keys}"
        );
    }
}

#[test]
fn developer_terms_and_context() {
    for (input, expected) in [
        ("awsiam", "AWS IAM"),
        (
            "awsidentityandaccessmanagement",
            "AWS Identity and Access Management",
        ),
        ("awscdkv2", "AWS CDK v2"),
        ("awscliv2", "AWS CLI v2"),
        ("awscli2deawswotsukau.", "AWS CLI v2でAWSを使う。"),
        ("awspowershell", "AWS Tools for PowerShell"),
        ("cloud9", "AWS Cloud9"),
        ("s3standardianoryoukin", "S3 Standard-IAの料金"),
        (
            "s3intelligenttieringwotsukau.",
            "S3 Intelligent-Tieringを使う。",
        ),
        (
            "s3glacierflexibleretrieval",
            "S3 Glacier Flexible Retrieval",
        ),
        ("Amazon S3 Standard", "Amazon S3 Standard"),
        ("S3_STANDARD_IA", "S3_STANDARD_IA"),
        ("GLACIER_IR", "GLACIER_IR"),
        ("main", "main"),
        ("Main", "Main"),
        ("mainburanchinima-jisuru.", "mainブランチにマージする。"),
        ("mainichiko-dowokaku.", "毎日コードを書く。"),
        ("mainasunoatai", "マイナスの値"),
        ("awssdkforjavascript", "AWS SDK for JavaScript"),
        ("awssdkforpython", "AWS SDK for Python"),
        ("rdspostgres", "Amazon RDS for PostgreSQL"),
        ("googlecomputeengine", "Google Compute Engine"),
        ("boto3", "Boto3"),
        (
            "cloudfrontnodhisutoribyu-shon",
            "Amazon CloudFrontのディストリビューション",
        ),
        ("ashitahaamegafurisoudesu.", "明日は雨が降りそうです。"),
        ("korehafuridesu.", "これは不利です。"),
        (
            "s3nifairuwoappuro-dosuru.",
            "Amazon S3にファイルをアップロードする。",
        ),
        (
            "tsugini`aws sso login`wojikkousuru.",
            "次に`aws sso login`を実行する。",
        ),
    ] {
        assert_eq!(convert(input), expected, "{input}");
    }
}

#[test]
fn cloud_spellings_acronyms_and_typographical_errors() {
    for (input, expected) in [
        ("bedrockagentcorewotsukau", "Amazon Bedrock AgentCoreを使う"),
        ("agentcore", "Amazon Bedrock AgentCore"),
        ("costexplorer", "AWS Cost Explorer"),
        ("ssmparameterstore", "AWS Systems Manager Parameter Store"),
        ("fsxontap", "Amazon FSx for NetApp ONTAP"),
        ("googlecloudrun", "Google Cloud Run"),
        ("googlecloudsql", "Google Cloud SQL"),
        ("cloudbigtable", "Cloud Bigtable"),
        ("cloudspanner", "Cloud Spanner"),
        ("ocidatacatalog", "OCI Data Catalog"),
        ("ociwaf", "OCI Web Application Firewall"),
        ("objectstorage", "Object Storage"),
        ("microsoftentra", "Microsoft Entra"),
        ("microsoftentraidnoninnshou", "Microsoft Entra IDの認証"),
        ("azurevpnGateway", "Azure VPN Gateway"),
        ("gcpdebigquerywotsukau.", "Google CloudでBigQueryを使う。"),
        (
            "cloudrunkaracloudsqlnisetsuzokusuru.",
            "Cloud RunからCloud SQLに接続する。",
        ),
        ("gcstonodejs", "Cloud StorageとNode.js"),
        ("pubsubnikirokusuru", "Pub/Subに記録する"),
        (
            "azurefunctionsdecosmosdbwotsukau",
            "Azure FunctionsでAzure Cosmos DBを使う",
        ),
        ("entraidnoninnshou", "Microsoft Entra IDの認証"),
        (
            "ociobjectstoragenifairuwohozonsuru",
            "OCI Object Storageにファイルを保存する",
        ),
        ("ocideokewotsukau.", "OCIでOCI Kubernetes Engineを使う。"),
        ("amazonquicksight", "Amazon QuickSight"),
        ("awsquicksight", "AWS Quick Sight"),
        ("cloudshell", "AWS CloudShell"),
        ("googlecloudshell", "Google Cloud Shell"),
        ("EKS", "Amazon EKS"),
        ("ecs", "Amazon ECS"),
        ("ecr", "Amazon ECR"),
        ("gke", "Google Kubernetes Engine"),
        ("aks", "Azure Kubernetes Service"),
        ("oke", "OCI Kubernetes Engine"),
        ("biguqery", "BigQuery"),
        ("cloudurn", "Cloud Run"),
        ("ocicomptue", "OCI Compute"),
        ("azurfeunctions", "Azure Functions"),
        ("biggukueri", "BigQuery"),
    ] {
        assert_eq!(convert(input), expected, "{input}");
    }
}

#[test]
fn an_explicit_brand_stays_until_the_user_selects_a_change() {
    use std::collections::BTreeSet;
    let mut names = BTreeSet::new();
    for row in include_str!("../data/aws-sources.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let mut fields = row.split('\t');
        names.insert(fields.next().unwrap());
        if let Some(long) = fields.nth(1) {
            names.insert(long);
        }
    }
    for row in include_str!("../data/cloud.tsv").lines() {
        if let Some(col) = row.strip_prefix("aws\t") {
            names.insert(col.split('\t').next().unwrap());
        }
    }
    // The compact spellings of Amazon QuickSight and AWS Quick Sight
    // are each valid products. Exact spellings have their own test.
    let exact: BTreeSet<_> = names
        .iter()
        .flat_map(|name| {
            let lower = name.to_ascii_lowercase();
            [lower.replace(' ', ""), lower]
        })
        .collect();
    let mut failures = vec![];
    let mut tested = 0;
    let mut overlaps = 0;
    for name in names {
        let Some((other, suffix)) = name
            .strip_prefix("AWS ")
            .map(|s| ("Amazon", s))
            .or_else(|| name.strip_prefix("Amazon ").map(|s| ("AWS", s)))
        else {
            continue;
        };
        let typed = format!("{other} {suffix}");
        for input in [typed.to_ascii_lowercase().replace(' ', ""), typed] {
            if exact.contains(&input.to_ascii_lowercase()) {
                overlaps += 1;
                continue;
            }
            for (keys, expected) in [("", ""), ("wotsukau", "を使う")] {
                let mut editor = Session::default();
                for c in input.chars().chain(keys.chars()) {
                    editor.key(c);
                }
                tested += 1;
                let state = editor.state();
                let target = format!("{input}{expected}");
                let choice = state
                    .segments
                    .first()
                    .filter(|s| s.end == input.len())
                    .and_then(|s| s.choices.iter().take(3).position(|c| c == name));
                let unchanged = state.preedit == target
                    && editor.clone().key("Enter").commit.as_deref() == Some(&target);
                let revision = state.revision;
                let selected = choice.is_some_and(|choice| {
                    editor
                        .apply(Event::Choose {
                            revision,
                            segment: 0,
                            choice,
                        })
                        .handled
                        && editor.key("Enter").commit.unwrap() == format!("{name}{expected}")
                });
                if !unchanged || !selected {
                    failures.push(format!(
                        "{input}{keys} → {name}（原文維持 {unchanged}、選択 {selected}）"
                    ));
                }
            }
        }
    }
    println!(
        "明示ブランドの保持と提案 {}/{}、登録表記との重複 {overlaps} 通り",
        tested - failures.len(),
        tested
    );
    assert!(tested >= 1_000);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn precise_short_forms_and_former_names_remain_selectable() {
    for (input, choice) in [
        ("AWS Chatbot", "Amazon Q Developer in chat applications"),
        ("AWS SSO", "AWS IAM Identity Center"),
        ("AWS Single Sign-On", "AWS IAM Identity Center"),
        ("AWS IAM", "AWS Identity and Access Management"),
        ("Google Compute Engine", "Compute Engine"),
        ("Amazon Connect", "Amazon Connect Customer"),
        ("AWS Bedrock AgentCore", "Amazon Bedrock AgentCore"),
        ("Cloud Bigtable", "Bigtable"),
        ("Cloud Spanner", "Spanner"),
        ("Object Storage", "OCI Object Storage"),
        ("AKS", "Azure Kubernetes Service"),
        ("GKE", "Google Kubernetes Engine"),
        ("OKE", "OCI Kubernetes Engine"),
        ("GCS", "Cloud Storage"),
        ("Azure AD", "Microsoft Entra ID"),
        ("Amazon QuickSight", "AWS Quick Sight"),
        ("AWS CloudFront", "Amazon CloudFront"),
        ("Cloud Functions", "Cloud Run functions"),
        ("Amazon AppStream 2.0", "Amazon WorkSpaces Applications"),
    ] {
        let mut session = Session::default();
        for key in input.chars() {
            session.key(key);
        }
        assert_eq!(session.state().preedit, input);
        assert!(
            session
                .state()
                .segments
                .iter()
                .any(|s| s.choices.iter().any(|n| n == choice)),
            "{input}"
        );
        assert_eq!(session.key("Enter").commit.unwrap(), input);
    }
    for name in [
        "ECK",
        "GKS",
        "AKE",
        "AKX",
        "OCX",
        "OKX",
        "BigQueryClient",
        "cloudRunServiceName",
        "OCIObjectStorageClient",
        "azure_functions",
        "us-central1-a",
        "asia-northeast1",
        "ap-tokyo-1",
        "gs://demo/cloudrun",
        "ocid1.instance.oc1.ap-tokyo-1.example",
        "gsutil cp file gs://demo",
        "gcloud run deploy cloudrun",
        "oci network vcn list",
        "oci os bucket list",
        "az aks get-credentials --name demo",
        "az storage blob list",
        "pub/sub/log.txt",
        "api.example.org/v1/pub/sub",
        "https://example.org/pub/sub",
        "bq query 'SELECT * FROM dataset.table'",
        "Use Cloud Run with BigQuery.",
    ] {
        assert_eq!(convert(name), name, "{name}");
    }
}

#[test]
fn standards_identifiers_have_explicit_editions_and_literal_boundaries() {
    for (input, expected) in [
        ("iso27001", "ISO/IEC 27001"),
        ("isoiec27001:2022", "ISO/IEC 27001:2022"),
        ("iso27001:2013", "ISO/IEC 27001:2013"),
        ("iso 27002:2022", "ISO/IEC 27002:2022"),
        ("nistcsf", "NIST CSF"),
        ("nistcsf20", "NIST CSF 2.0"),
        ("nist80053r5", "NIST SP 800-53 Rev. 5"),
        ("pcidss401", "PCI DSS v4.0.1"),
        ("sha256wotsukau", "SHA-256を使う"),
        ("sha 512", "SHA-512"),
        ("iso8601nokeishiki", "ISO 8601の形式"),
        ("ieee80211ax", "IEEE 802.11ax"),
        ("ieee754", "IEEE 754"),
        ("rfc9110woyomu", "RFC 9110を読む"),
        ("rfc8259", "RFC 8259"),
        ("rfc-3339", "RFC 3339"),
        ("jisx0208", "JIS X 0208"),
        ("utf8tosjis", "UTF-8とShift_JIS"),
        ("wcag22", "WCAG 2.2"),
        ("tls13", "TLS 1.3"),
        ("tcpip", "TCP/IP"),
        ("http3", "HTTP/3"),
        ("openidconnect1.0", "OpenID Connect 1.0"),
        ("ecma262", "ECMA-262"),
    ] {
        assert_eq!(convert(input), expected, "{input}");
    }
    for input in [
        "rfc999999",
        "rfc 999999",
        "nist sp 800-999",
        "sha999",
        "sha-999",
        "iso/iec 27002:2099",
        "pcidss4.0.9",
        "RFC 9110",
        "ISO 8601-1:2019",
        "ISO/IEC 27001:2013",
        "ISO/IEC 27001:2099",
        "iso27001:2099",
        "ISO_8601",
        "RFC_9110_TEST",
        "HTTP/3/test",
        "https://example.org/ISO/IEC/27001",
        "ISO-8859-1.txt",
        "src/shift_jis.rs",
        "http://example.com:8080",
        "lambda:InvokeFunction",
        "2026-12-29T17:45:00+09:00",
        "urn:ietf:rfc:9110",
    ] {
        assert_eq!(convert(input), input, "{input}");
    }
}

#[test]
fn unknown_identifiers_and_command_arguments_are_not_partial_product_matches() {
    for input in [
        "awsunknown",
        "azurestorageaccount",
        "gcpresource",
        "ociobjectstorageclient",
        "lambdafunction",
        "objectstorageclient",
        "terraformapply",
        "uint64",
        "test123",
        "rfc9111test",
        "SHA256SUMS",
        "sha256:abc123",
        "sha256sum -c checksums.txt",
        "dotnet build",
        "dotnet test",
        "go run main.go",
        "systemctl restart nginx",
        "openssl dgst -sha256 data",
        "PowerShell Get-ChildItem",
        "aws bedrock-agent list-agents",
        "oci os object list --bucket-name demo",
        "az webapp list",
        "gcloud run services list",
        "connect",
    ] {
        assert_eq!(convert(input), input, "{input}");
    }
}

#[test]
fn service_names_are_never_each_others_typos() {
    for (input, expected) in [
        ("secretmanager", "Secret Manager"),
        ("secretsmanager", "AWS Secrets Manager"),
        ("secretsmanagerwotsukau", "AWS Secrets Managerを使う"),
        ("secretmanagerwotsukau", "Secret Managerを使う"),
        ("cloudshell", "AWS CloudShell"),
        ("googlecloudshell", "Google Cloud Shell"),
        ("docker compose", "Docker Compose"),
        ("docker composewotsukau", "Docker Composeを使う"),
        ("docker compose up -d", "docker compose up -d"),
        ("docker compose ps", "docker compose ps"),
        ("azuremaSHinLearningClient", "azuremaSHinLearningClient"),
        ("a-ruefushi-9110woyomu", "RFC 9110を読む"),
        ("eichithi-thi-pi-2desu.", "HTTP/2です。"),
        ("aiesuo-aii-shi-27001wotsukau", "ISO/IEC 27001を使う"),
        ("ocirote-shon_123", "ocirote-shon_123"),
        ("o-shi-aifairusutore-ji", "OCI File Storage"),
        ("ajyu-rumashinra-ningu", "Azure Machine Learning"),
        ("amazonkyu-bijinesu", "Amazon Q Business"),
        ("gu-gurukuraudosheru", "Google Cloud Shell"),
    ] {
        assert_eq!(convert(input), expected, "{input}");
    }
}

#[test]
fn ambiguous_cloud_typo_stays_raw_until_the_user_selects_a_service() {
    let mut session = Session::default();
    for key in "esanywhere".chars() {
        session.key(key);
    }
    assert_eq!(session.state().preedit, "esanywhere");
    assert_eq!(session.clone().key("Enter").commit.unwrap(), "esanywhere");
    for service in ["Amazon ECS Anywhere", "Amazon EKS Anywhere"] {
        let choice = session.state().segments[0]
            .choices
            .iter()
            .take(3)
            .position(|s| s == service)
            .unwrap();
        let mut selected = session.clone();
        assert!(
            selected
                .apply(Event::Choose {
                    revision: session.state().revision,
                    segment: 0,
                    choice,
                })
                .handled
        );
        for key in "wotsukau".chars() {
            selected.key(key);
        }
        assert_eq!(
            selected.key("Enter").commit.unwrap(),
            format!("{service}を使う")
        );
    }
}

#[test]
fn cloud_typo_policy_has_a_live_exact_spelling_and_respects_the_off_switch() {
    let mut checked = 0;
    for row in include_str!("../data/cloud-typos.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let mut fields = row.split('\t');
        let key = fields.nth(1).unwrap();
        let target = fields.next().unwrap();
        assert_eq!(convert(key), target);
        let mut typo = key.as_bytes().to_vec();
        let pos = typo.windows(2).position(|w| w[0] != w[1]).unwrap();
        typo.swap(pos, pos + 1);
        let typo = String::from_utf8(typo).unwrap();
        let mut session = Session::default();
        session.apply(Event::Options {
            options: Options {
                fix: false,
                ..Options::default()
            },
        });
        for c in typo.chars() {
            session.key(c);
        }
        assert_eq!(session.key("Enter").commit.unwrap(), typo);
        checked += 1;
    }
    assert!(checked >= 144);
}

#[test]
fn a_standalone_product_can_also_be_part_of_a_longer_name() {
    for (input, expected) in [
        ("datastream", "Datastream"),
        ("kinesistodatastream", "Amazon KinesisとDatastream"),
        ("kinesisdatastreams", "Amazon Kinesis Data Streams"),
        ("amazonkinesisdatastream", "Amazon Kinesis Data Streams"),
        (
            "amazonkinesisdatastreamnosettei",
            "Amazon Kinesis Data Streamsの設定",
        ),
        ("kinesisDataStream", "kinesisDataStream"),
        ("KinesisDataStream", "KinesisDataStream"),
        ("alloydbmoni", "AlloyDB Omni"),
        ("alloydbni", "AlloyDB for PostgreSQLに"),
        ("alloydbnimo", "AlloyDB for PostgreSQLにも"),
        ("alloydbmoniwotsukau", "AlloyDB Omniを使う"),
        ("ocicomputte", "OCI Compute"),
        ("azurecosmosddb", "Azure Cosmos DB"),
        ("amazontranslatte", "Amazon Translate"),
        ("azurecloudshell", "Azure Cloud Shell"),
        ("googlecloudshell", "Google Cloud Shell"),
        ("cloudshell", "AWS CloudShell"),
        ("oci speech", "OCI Speech"),
        (
            "oci speech transcription-job list",
            "oci speech transcription-job list",
        ),
        (
            "oci speech transcription-task list",
            "oci speech transcription-task list",
        ),
    ] {
        assert_eq!(convert(input), expected, "{input}");
    }
    let mut editor = Session::default();
    for c in "kinesisdatastream".chars() {
        editor.key(c);
    }
    assert_eq!(editor.state().preedit, "kinesisdatastream");
    assert_eq!(
        editor.clone().key("Enter").commit.unwrap(),
        "Amazon Kinesis Data Streams"
    );
    editor.apply(Event::Options {
        options: Options {
            fix: false,
            ..Options::default()
        },
    });
    assert_eq!(editor.key("Enter").commit.unwrap(), "kinesisdatastream");
}

#[test]
fn english_fragments_do_not_preempt_known_service_names() {
    for (input, expected) in [
        ("eventacr", "Eventarc"),
        ("eventacrwotsukau", "Eventarcを使う"),
        ("kinesisdatastream", "Amazon Kinesis Data Streams"),
        (
            "kinesisdatastreamwotsukau",
            "Amazon Kinesis Data Streamsを使う",
        ),
        ("azurecontainerappwotsukau", "Azure Container Appsを使う"),
        ("OpenAPIwotsukau", "OpenAPIを使う"),
        ("OpenTelemetrywotsukau", "OpenTelemetryを使う"),
        ("OpenID Connectde", "OpenID Connectで"),
        ("readMewoyomu", "READMEを読む"),
        ("cifastconnectwotsukau", "OCI FastConnectを使う"),
        ("ciobjectstoragewotsukau", "OCI Object Storageを使う"),
        ("cinetworkfirewallwotsukau", "OCI Network Firewallを使う"),
        ("gitdemainichipushsuru.", "Gitで毎日プッシュする。"),
        ("ciwotsukau", "CIを使う"),
        ("CIObjectStorage", "CIObjectStorage"),
        ("backupwotsukau.", "AWS Backupを使う。"),
        ("awsbackupwohozonsuru.", "AWS Backupを保存する。"),
        ("AWS Backupwotoru.", "AWS Backupを取る。"),
        ("backupkarafukugensuru.", "バックアップから復元する。"),
    ] {
        assert_eq!(convert(input), expected, "{input}");
    }
    for (input, product) in [
        ("stepfunction", "AWS Step Functions"),
        ("cloudrunfunction", "Cloud Run functions"),
        ("azurefile", "Azure Files"),
        ("azurefunction", "Azure Functions"),
        ("ocifunction", "OCI Functions"),
        ("azurepipeline", "Azure Pipelines"),
        ("cloudTask", "Cloud Tasks"),
        ("CloudTask", "Cloud Tasks"),
        ("cloudtask", "Cloud Tasks"),
    ] {
        let mut editor = Session::default();
        for c in input.chars() {
            editor.key(c);
        }
        assert_eq!(editor.state().preedit, input);
        assert_eq!(editor.clone().key("Enter").commit.unwrap(), input);
        assert!(editor.state().segments[0]
            .choices
            .iter()
            .take(3)
            .any(|c| c == product));
        for c in "wotsukau".chars() {
            editor.key(c);
        }
        assert_eq!(
            editor.key("Enter").commit.unwrap(),
            format!("{product}を使う")
        );
    }
}

#[test]
fn volitional_verbs_and_homophonous_technical_terms() {
    for (input, expected) in [
        ("lambdanofunctionwotsukurou.", "AWS Lambdaの関数を作ろう。"),
        ("pythondecodewokakou.", "Pythonでコードを書こう。"),
        ("mainbranchwotsukaou.", "mainブランチを使おう。"),
        ("issuewoyomou.", "Issueを読もう。"),
        ("lambdawotsukattemiyou.", "AWS Lambdaを使ってみよう。"),
        ("tsukurouka?", "作ろうか？"),
        ("sagyouwohajimeyou.", "作業を始めよう。"),
        ("hikoukinoyoyakuwosuru.", "飛行機の予約をする。"),
        ("datawokakousuru.", "データを加工する。"),
        ("databasewoikousuru.", "データベースを移行する。"),
        ("gakkouniikou.", "学校に行こう。"),
        ("gakkouheikou.", "学校へ行こう。"),
        ("kyouno14jiikouni", "今日の14時以降に"),
        ("1wotasou.", "1を足そう。"),
        ("heikou", "並行"),
        ("tasou", "多層"),
        ("ikou", "移行"),
    ] {
        assert_eq!(convert(input), expected, "{input}");
    }
}

#[test]
fn english_words_with_product_fragments_or_near_matches() {
    // Deleting the initial "t" or final "s" makes a real English word.
    // The product is still available as an explicit choice.
    for (word, product) in [
        ("extract", "Amazon Textract"),
        ("organization", "AWS Organizations"),
    ] {
        let mut editor = Session::default();
        for c in word.chars() {
            editor.key(c);
        }
        let state = editor.state();
        assert_eq!(state.preedit, word);
        let choice = state.segments[0]
            .choices
            .iter()
            .position(|s| s == product)
            .unwrap();
        assert!(
            editor
                .apply(Event::Choose {
                    revision: editor.state().revision,
                    segment: 0,
                    choice,
                })
                .handled
        );
        assert_eq!(editor.key("Enter").commit.unwrap(), product);
    }
    for input in [
        "cognition",
        "recognition",
        "extract",
        "organization",
        "extraction",
        "imagerecognition",
        "imageRecognition",
        "image recognition",
        "speech recognition",
        "session",
        "arnName",
        "recognitionAPI",
        "organizationname",
        "recognitionService",
        "recognitionKey",
        "Please extract the text from this image.",
        "Voice recognition is enabled.",
    ] {
        assert_eq!(convert(input), input, "{input}");
    }
    for (keys, text) in [
        ("amazonrecognition", "amazonrecognition"),
        ("rekognition", "Amazon Rekognition"),
        ("textract", "Amazon Textract"),
        ("organizations", "AWS Organizations"),
        ("organizationwotsukau.", "organizationを使う。"),
        ("recognitionwotsukau.", "recognitionを使う。"),
        ("extractwotsukau.", "extractを使う。"),
        ("visionapi", "Vision API"),
        ("fastapi", "FastAPI"),
        ("openapi", "OpenAPI"),
        ("site", "して"),
        ("youryou", "容量"),
    ] {
        assert_eq!(convert(keys), text, "{keys}");
    }
}

#[test]
fn english_vocabulary_does_not_activate_cloud_spelling_correction() {
    for word in include_str!("../data/english.txt").split_ascii_whitespace() {
        let expected = match word {
            "amazon" => "Amazon",
            "bash" => "Bash",
            "backup" => "AWS Backup",
            "batch" => "AWS Batch",
            "config" => "AWS Config",
            "issue" => "Issue",
            "organizations" => "AWS Organizations",
            other => other,
        };
        assert_eq!(convert(word), expected, "{word}");
    }
}

#[test]
fn quantity_symbols_keep_their_case_space_and_value() {
    for (input, expected) in [
        ("iec80000-13:2025", "IEC 80000-13:2025"),
        ("iec80000-13woyomu", "IEC 80000-13を読む"),
        ("1GiBto1GBnochigai", "1GiBと1GBの違い"),
        ("1GiBha1024MiBdesu.", "1GiBは1024MiBです。"),
        ("1KBto1kBnochigai", "1KBと1kBの違い"),
        ("10GiBnosutore-ji", "10GiBのストレージ"),
        ("10 GBnomemori", "10 GBのメモリ"),
        (
            "memoriwo8GBkara16GBnifuyasu.",
            "メモリを8GBから16GBに増やす。",
        ),
        ("8GiBnomemorinihenkousuru.", "8GiBのメモリに変更する。"),
        ("1TBnoSSD", "1TBのSSD"),
        ("3.5GHznoCPU", "3.5GHzのCPU"),
        ("cpuha2.5GHzdesu.", "CPUは2.5GHzです。"),
        ("1Gbpsnokaisen", "1Gbpsの回線"),
        ("10Gbit/snokaisen", "10Gbit/sの回線"),
        ("1000Mbpsnotaiikihaba", "1000Mbpsの帯域幅"),
        ("512MiBwoherasu", "512MiBを減らす"),
        ("500msdematsu", "500msで待つ"),
        (
            "1kibibaitoha1024baitodesu.",
            "1キビバイトは1024バイトです。",
        ),
        (
            "1kirobaitoha1000baitodesu.",
            "1キロバイトは1000バイトです。",
        ),
        ("gibibaito", "ギビバイト"),
        ("gigabaito", "ギガバイト"),
        ("koreha8bittodesu.", "これは8ビットです。"),
    ] {
        assert_eq!(convert(input), expected, "{input}");
    }
    for input in [
        "iec80000-13:2030",
        "1GB",
        "1Gb",
        "1kb",
        "2.5GHz",
        "1KiB",
        "noCPU",
        "report1.5GiB.csv",
        "8Gbps-series",
        "8GB_SECRET",
        "foo1GBnoCPU",
        "https://example.org/1Gibnomemori",
        "1KiBnosutore-ji.tar.gz",
        "git switch main",
        "aws s3 cp s3://demo/1GB ./1GB",
    ] {
        assert_eq!(convert(input), input, "{input}");
    }
}
