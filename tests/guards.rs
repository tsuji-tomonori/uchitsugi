//! Additional examples from development. These are regression tests, not a holdout set.
use uchitsugi::{Context, Event, Kind, Options, Session};

fn typed(keys: &str, options: Options) -> Session {
    let mut session = Session::new(Context::Prose, options);
    for key in keys.chars() {
        session.key(key);
    }
    session
}

fn final_text(keys: &str) -> String {
    typed(keys, Options::default())
        .apply(Event::Commit)
        .commit
        .unwrap()
}

#[test]
fn exact_technical_names_and_neighbours_survive() {
    for name in [
        "OpenAPI",
        "OpenAI",
        "AWS IAM Identity Center",
        "IAM",
        "OAuth",
        "OAuth 2.0",
        "Auth0",
        "Amazon RDS",
        "Amazon Aurora DSQL",
        "Amazon CloudWatch Logs",
        "Amazon CloudWatch",
        "AWS CloudTrail",
        "AWS CloudFormation",
        "AWS Step Functions",
        "Amazon EventBridge Scheduler",
        "AWS CodeCommit",
        "AWS CodeDeploy",
        "AWS CodePipeline",
        "Amazon Kinesis Data Streams",
        "TypeScript",
        "JavaScript",
        "Python",
        "GitHub Actions",
        "GitHub",
        "Java",
        "React",
        "PostgreSQL",
        "API",
        "JWT",
        "PKCE",
        "HTML",
        "HTTP",
        "HTTPS",
        "JSON",
        "URL",
        "Git",
        "Docker",
        "GitLab",
        "Kubernetes",
        "SQL",
        "NoSQL",
        "macOS",
        "Node.js",
        "Linux",
        "UTF-8",
        "AWS",
        "AWS CDK",
        "AWS CLI",
        "Rust",
        "WSL",
    ] {
        let mut s = typed(name, Options::default());
        assert_eq!(s.state().preedit, name);
        assert!(
            s.state()
                .segments
                .iter()
                .all(|p| p.kind != Kind::Correction),
            "{name}"
        );
        assert_eq!(s.key("Enter").commit.unwrap(), name);
    }
    for name in [
        "ECX", "EBR", "SQX", "SXS", "EC", "APJ", "EK", "AKS", "GKE", "APIX", "AQS", "S4", "E3",
        "SSE",
    ] {
        let s = typed(name, Options::default());
        assert_eq!(s.state().preedit, name);
        assert!(s
            .state()
            .segments
            .iter()
            .all(|part| part.kind != Kind::Correction));
        assert_eq!(final_text(name), name);
    }
}

#[test]
fn declarations_and_structured_values_are_opaque_while_typing() {
    for (start, rest) in [
        ("public ", "static void main(String[] args) {"),
        ("func ", "main() {"),
        ("async fn ", "lambda(event: Value) {"),
        ("int m", "ain(int argc, char** argv)"),
        ("  {\"", "service\": \"lamdba\"}"),
        ("[{", "\"service\": \"s3\"}]"),
        ("  \"service\":", " \"lambda\""),
        ("  'function':", " 'lambda'"),
        ("service: \"", "lambda\""),
        (
            "aws dynamodb query ",
            "--table-name lambda --index-name EKS",
        ),
        ("aws dynamodb scan ", "--table-name s3"),
        ("aws s3 presign ", "s3://example/lambda"),
        (
            "oci speech transcription-job list ",
            "--compartment-id lambda",
        ),
        ("oci os object bulk-upload ", "--bucket-name s3"),
        ("oci resource-manager stack list ", "--display-name lambda"),
        ("oci session authenticate ", "--profile-name lambda"),
        ("psql ", "-d lambda"),
        ("EXPLAIN SELECT ", "lambda FROM s3"),
        ("create index ", "lambda on ecr (id)"),
        ("ALTER TABLE ", "s3 ADD COLUMN lambda text;"),
    ] {
        let mut editor = typed(start, Options::default());
        for key in rest.chars() {
            let reply = editor.key(key);
            assert_eq!(reply.state.raw, reply.state.preedit, "{start}{rest}");
            assert!(reply
                .state
                .segments
                .iter()
                .all(|s| s.kind != Kind::Correction));
        }
        assert_eq!(
            editor.key("Enter").commit.unwrap(),
            format!("{start}{rest}")
        );
    }
    assert_eq!(final_text("  \"lambda\","), "  \"lambda\",");
    assert_eq!(final_text("// lambdawotsukau."), "// AWS Lambdaを使う。");
}

#[test]
fn dotted_labels_need_a_boundary_before_a_japanese_continuation() {
    for key in [
        "node.jsnode",
        "node.jsnode.com",
        "next.jsdate.json",
        "node.jsdev.io",
        "node.jswotsukau.sh",
        "node.jsindex.ts",
        "oauth2.0node",
        "x.509delete",
        "awssdkfor.netnode",
        "amazonsdkfor.netnode",
        "awsappstream2.0node",
        "awsappstream2.0.json",
        "https://awsappstream2.0.example/test",
    ] {
        assert_eq!(final_text(key), key, "{key}");
    }
    for (key, text) in [
        ("node.jsdeAPIwotsukuru.", "Node.jsでAPIを作る。"),
        ("node.jstopython", "Node.jsとPython"),
        (
            "node.jswojikkousuru.pythondeapiwotsukuru.",
            "Node.jsを実行する。PythonでAPIを作る。",
        ),
        ("x.509noshoumeisho", "X.509の証明書"),
        ("tls1.3woyuukounisuru.", "TLS 1.3を有効にする。"),
        (
            "AWS SDK for .NETdeAPIwotsukuru.",
            "AWS SDK for .NETでAPIを作る。",
        ),
    ] {
        assert_eq!(final_text(key), text, "{key}");
    }
}

#[test]
fn no_substring_rewrites_inside_identifiers_or_commands() {
    for text in [
        "deleteKey",
        "DeleteNetwork",
        "deleteQuery",
        "useStorage",
        "postStorage",
        "readMessage",
        "ReadMessage",
        "openDatabase",
        "DynamoDBClient",
        "AmazonS3Client",
        "LambdaHandler",
        "getLambda",
        "handleLambdaEvent",
        "S3Bucket",
        "APIGatewayProxyEvent",
        "lambdaHandler",
        "S3Client",
        "EC2Instance",
        "CloudWatchClient",
        "S3_BUCKET",
        "AWS::DynamoDB::Table",
        "s3:GetObject",
        "s3:ListBucket",
        "s3:*",
        "s3:Get*",
        "lambda:InvokeFunction",
        "dynamodb:Query",
        "ec2:DescribeInstances",
        "iam:PassRole",
        "aws:SourceArn",
        "aws:PrincipalTag/Team",
        "S3.*",
        "::Lambda",
        "std::vector<aws::lambda::Request>",
        "Aws::S3::S3Client",
        "abc_lambda_handler",
        "LamdbaHandler",
        "aws-sdk",
        "lambda-handler",
        "aws-lambda-demo",
        "DynamoDB-table",
        "example-bucket",
        "prefix/Lamdba.json",
        "./lambda",
        "../src/lambda.ts",
        "C:\\data\\Lambda",
        "AWS_ACCESS_KEY_ID",
        "v2.0.0-beta",
        "us-west-2",
        "eu-central-1",
        "ap-southeast-2",
        "arn:aws:lambda:us-east-1:123456789012:function:Lamdba",
        "s3://Lamdba/dev/CloudWtach.json",
        "https://example.org/lamdba?target=EKS",
        "Dev+Lambda@example.org",
        "localhost:8080",
        "config.yaml",
        "192.168.2.1",
        "ECS/EKS",
        "JSON.stringify(data)",
        "lambda x: x + 1",
        "foo = \"DyanmoDB\"",
        "from boto3 import client",
        "import boto3",
        "def lambda_handler(event, context):",
        "aws --version",
        "aws s3 ls",
        "aws sts get-caller-identity",
        "aws logs tail /aws/lambda/my-fn",
        "aws lambda list-functions",
        "git switch -c test",
        "cd ~/src/infra",
        "ls -la",
        "npm install aws-cdk-lib",
        "docker run -it alpine",
        "$ aws s3 ls",
        "kubectl get pods",
        "`lambda x: x + 1`",
        "`aws s3 cp",
        "<LambdaHandler>",
    ] {
        assert_eq!(final_text(text), text);
    }
}

#[test]
fn english_words_and_sentences() {
    for text in [
        "hello",
        "world",
        "Hello, world!",
        "Good morning!",
        "I use AWS Lambda.",
        "Run DynamoDB on localhost.",
        "Lambda functions",
        "CloudWatch metrics",
        "VPC endpoints",
        "This guide is better than the first one.",
        "ECS vs ECR",
        "Amazon CloudWatch monitors Amazon DynamoDB.",
        "We deploy Lambdas to Amazon S3.",
        "Please review this code.",
        "Can we use FastAPI?",
        "What is the difference between ECS and EKS?",
        "The function returns an error.",
        "This is a test.",
        "Build an API using Python.",
        "DynamoDB is fast.",
        "We use AWS CloudFront.",
        "Use Lamdba with DyanmoDB.",
        "GitHub Copilot",
        "React Native",
        "Amazon Kinesis",
        "AWS Lambda Powertools",
        "Amazon S3 Glacier",
    ] {
        assert_eq!(final_text(text), text);
    }
}

#[test]
fn mix_and_romanization() {
    for (keys, want) in [
        ("ninsyoutoninka", "認証と認可"),
        ("gakkouniiku", "学校に行く"),
        ("watashiwa", "私は"),
        ("kyouwaiitenkidesu.", "今日はいい天気です。"),
        ("kawa", "川"),
        ("wa", "わ"),
        ("ashitanokaigiwa", "明日の会議は"),
        ("wakarimashita.", "分かりました。"),
        ("konnnichiha", "こんにちは"),
        ("sakka-", "さっかー"),
        ("kanpai", "かんぱい"),
        ("n'ya", "んや"),
        ("shashin", "しゃしん"),
        ("kyounotenkiha?", "今日の天気は？"),
        ("nihonngowonyuuryokusuru", "日本語を入力する"),
        ("yoroshikuonegaishimasu.", "よろしくお願いします。"),
        (
            "kaiginojikanwokakuninshitekudasai.",
            "会議の時間を確認してください。",
        ),
        ("ashitahagaxtukouniiku.", "明日はがっこうに行く。"),
        (
            "kyouhaiitenkidesu.ashitahaamedesu.",
            "今日はいい天気です。明日は雨です。",
        ),
        (
            "kanjiwohenkansuru.kanjiwohenkansuru.",
            "漢字を変換する。漢字を変換する。",
        ),
        (
            "AWS CloudFormationdeAmazon S3wosakuseisuru.",
            "AWS CloudFormationでAmazon S3を作成する。",
        ),
        ("AWS Lamdba", "AWS Lambda"),
        ("awslamdba", "AWS Lambda"),
        ("AmazonDyanmoDBdesu.", "Amazon DynamoDBです。"),
        ("amazoncloudwtachwotsukau", "Amazon CloudWatchを使う"),
        ("Amazon DyanmoDB", "Amazon DynamoDB"),
        ("Amazon API Gatway", "Amazon API Gateway"),
        ("korehaAmazon S3desu.", "これはAmazon S3です。"),
        (
            "fastapidesa-ba-wotsukurimasu.",
            "FastAPIでサーバーを作ります。",
        ),
        (
            "lambdano`lambda x: x + 1`wotsukau",
            "AWS Lambdaの`lambda x: x + 1`を使う",
        ),
        ("lambdanoURLwonyuuryokusuru.", "AWS LambdaのURLを入力する。"),
        (
            "AWS Lambdades3niroguwohozonshimasu.",
            "AWS LambdaでAmazon S3にログを保存します。",
        ),
        ("node.jswotsukau", "Node.jsを使う"),
        ("kuraudowocchinihozon", "Amazon CloudWatchに保存"),
        ("cloudshellniidousuru", "AWS CloudShellにいどうする"),
    ] {
        assert_eq!(final_text(keys), want, "{keys}");
    }
}

#[test]
fn uncertain_matches_must_be_explicitly_selected() {
    for (key, alternative) in [
        ("lambdxa", "AWS Lambda"),
        ("baxtch", "AWS Batch"),
        ("lambdp", "AWS Lambda"),
        ("aurorasql", "Amazon Aurora DSQL"),
        ("AWS DyanmoDB", "Amazon DynamoDB"),
        ("Amazon Lambda", "AWS Lambda"),
        ("AmazonLambda", "AWS Lambda"),
        ("AWSCloudFront", "Amazon CloudFront"),
        ("AWSDyanmoDB", "Amazon DynamoDB"),
        ("AWS CloudFront", "Amazon CloudFront"),
    ] {
        let mut s = typed(key, Options::default());
        assert_eq!(s.state().preedit, key);
        let piece = &s.state().segments[0];
        assert_eq!(piece.kind, Kind::Suggestion, "{key}");
        assert!(piece.choices.iter().take(3).any(|c| c == alternative));
        assert_eq!(s.key("Enter").commit.unwrap(), key);
    }
    for key in [
        "Lamdba",
        "CloudWtach",
        "DynamoD",
        "lamdbax",
        "dyanmodb",
        "Lammbda",
        "lambdp",
    ] {
        let mut s = typed(
            key,
            Options {
                fix: false,
                ..Options::default()
            },
        );
        assert_eq!(s.key("Enter").commit.unwrap(), key);
    }
}

#[test]
fn versions_and_namespaces_have_real_boundaries() {
    for name in [
        "python3.12",
        "python3.12.exe",
        "python3.12-dev",
        "Python3.12.tar.gz",
        "python3.12device",
        "python3.12dev",
        "java1.8.0",
        "v1.2.3",
        "v0.9.0-rc.2",
        "v1.2.3dev",
        "go1.24.0/linux",
        "https://example.com/python3.12deaws",
        "127.0.0.1",
        "AWS::S3::Bucket",
        "std::chrono::minutes",
    ] {
        assert_eq!(final_text(name), name, "{name}");
    }
    for (keys, expected) in [
        ("rust1.85deapiwotsukuru.", "Rust 1.85でAPIを作る。"),
        (
            "python3.11deAWS CDKwotsukau.",
            "Python 3.11でAWS CDKを使う。",
        ),
        ("v1.2.3nosettei", "v1.2.3の設定"),
        ("PostgreSQL16.2wotsukau.", "PostgreSQL 16.2を使う。"),
    ] {
        assert_eq!(final_text(keys), expected, "{keys}");
    }
}

#[test]
fn candidate_does_not_swallow_the_following_particle() {
    for (word, expected, corrected) in [
        ("lambxdanosettei", "lambxdaの設定", "AWS Lambdaの設定"),
        ("dynamxodbde", "dynamxodbで", "Amazon DynamoDBで"),
        ("lambdxawotsukau", "lambdxaを使う", "AWS Lambdaを使う"),
        (
            "aurorasqlwotsukau",
            "aurorasqlを使う",
            "Amazon Aurora DSQLを使う",
        ),
        ("astapinosettei", "astapiの設定", "FastAPIの設定"),
        (
            "apigatewxaynosettei",
            "apigatewxayの設定",
            "Amazon API Gatewayの設定",
        ),
        (
            "azuredepopswotsukau",
            "azuredepopsを使う",
            "Azure DevOpsを使う",
        ),
        (
            "ocimonitorizgnosettei",
            "ocimonitorizgの設定",
            "OCI Monitoringの設定",
        ),
    ] {
        let mut s = typed(word, Options::default());
        assert_eq!(s.state().preedit, expected);
        assert_eq!(s.state().segments[0].kind, Kind::Suggestion);
        let revision = s.state().revision;
        s.apply(Event::Choose {
            revision,
            segment: 0,
            choice: 1,
        });
        assert_eq!(s.state().preedit, corrected);
        assert_eq!(s.key("Enter").commit.unwrap(), corrected);
    }
}

#[test]
fn punctuation_in_connected_terms_does_not_break_path_protection() {
    for (keys, display) in [
        ("gcpdepub/subwotsukau.", "Google CloudでPub/Subを使う。"),
        ("pub/subtosnsnochigai", "Pub/SubとAmazon SNSの違い"),
        ("snstopub/subnochigai", "Amazon SNSとPub/Subの違い"),
        (
            "pub/subkaras3niikousuru.",
            "Pub/SubからAmazon S3に移行する。",
        ),
        (
            "githubactionsdeci/cdwokouchikusuru.",
            "GitHub ActionsでCI/CDを構築する。",
        ),
        ("s3toawssdkfor.net", "Amazon S3とAWS SDK for .NET"),
        (
            "azurevirtualdesktoptoamazonappstream2.0",
            "Azure Virtual DesktopとAmazon AppStream 2.0",
        ),
        ("pythontonode.js", "PythonとNode.js"),
        ("utf8toshift_jis", "UTF-8とShift_JIS"),
        (
            "shift_jiskarapub/subniikousuru.",
            "Shift_JISからPub/Subに移行する。",
        ),
        ("http/2tohttp/3nochigai", "HTTP/2とHTTP/3の違い"),
        ("awstoiso/iec27001", "AWSとISO/IEC 27001"),
    ] {
        let mut session = typed(keys, Options::default());
        assert_eq!(session.state().preedit, display, "{keys}");
        assert_eq!(session.key("Enter").commit.unwrap(), display, "{keys}");
    }
    for path in [
        "pub/subtosns.txt",
        "src/snstopub/sub",
        "snstopub/sub/logs",
        "gcpdepub/sub/notes",
        "unknownkarapub/sub",
        "pub/subtofiles",
        "pub/subnode",
        "pub/subdevice",
        "foo/pythontonode.js",
        "pythontonode.js.map",
        "node.jskaraawsniikousuru.json",
        "s3wotsukaimasu.sql",
        "s3desu.config.json",
        "shift_jisno/path",
        "s3toawssdkfor.net/config",
        "githubactionsdeci/cd.yml",
        "utf8toshift_jis_test",
        "https://pythontonode.js",
        "awstoiso/iec27001:2099",
        "git show HEAD:snstopub/sub",
        "`snstopub/sub`",
    ] {
        assert_eq!(final_text(path), path, "{path}");
    }
}

#[test]
fn exact_terms_and_japanese_boundaries_beat_shorter_fragments() {
    for (keys, expected) in [
        ("cognitto", "Amazon Cognito"),
        ("postgressqlwotsukau", "PostgreSQLを使う"),
        ("dattafirehosenosettei", "Amazon Data Firehoseの設定"),
        ("kinesiwotsukau", "Amazon Kinesisを使う"),
        ("sagemakerni", "Amazon SageMakerに"),
        ("sagemakeraidesu.", "Amazon SageMaker AIです。"),
        (
            "ocirtotsunagu",
            "Oracle Cloud Infrastructure Registryとつなぐ",
        ),
        ("godeapiwotsukuru.", "GoでAPIを作る。"),
        ("gotowotsukau", "gotoを使う"),
        ("gomennasai.", "ごめんなさい。"),
        ("gohannwotaberu", "ご飯を食べる"),
        ("gogono5jini", "午後の5時に"),
        ("nihongodekaku", "日本語で書く"),
        ("iso/iec27001:2022no", "ISO/IEC 27001:2022の"),
        ("pub/subde", "Pub/Subで"),
    ] {
        assert_eq!(final_text(keys), expected, "{keys}");
    }
    for key in [
        "goto",
        "goto error;",
        "go run main.go",
        "pub/subnode",
        "pub/subde.txt",
        "pub/sub/notes",
        "src/shift_jisno.h",
        "shift_jismode",
        "HTTP/3node",
        "python3.12monitor",
        "ISO/IEC27001:2022again",
        "iso/iec27001:2099",
    ] {
        assert_eq!(final_text(key), key, "{key}");
    }
}

#[test]
fn productive_verb_forms_and_alternatives() {
    for (keys, expected) in [
        ("kaiteimasu", "書いています"),
        ("te-buruwotsukurimasen", "テーブルを作りません"),
        ("tsukawanakatta", "使わなかった"),
        ("mouichido", "もういちど"),
        ("asobitai", "遊びたい"),
        ("kaishaniikimashou", "会社に行きましょう"),
        ("memo", "メモ"),
        ("kaiginiokuremasu", "会議に遅れます"),
        ("s3karayomikomemasu", "Amazon S3から読み込めます"),
    ] {
        assert_eq!(final_text(keys), expected, "{keys}");
    }
    let s = typed("kaeru", Options::default());
    assert_eq!(
        &s.state().segments[0].choices[..3],
        ["帰る", "変える", "買える"]
    );
    let s = typed("okureru", Options::default());
    assert_eq!(&s.state().segments[0].choices[..2], ["遅れる", "送れる"]);
}
