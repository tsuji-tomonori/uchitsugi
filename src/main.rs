//! Replay and local stdin/stdout bridge. No text is written to disk.
use std::{
    env,
    io::{self, BufRead, Write},
    process::ExitCode,
};
use uchitsugi::{Context, Event, Options, Reply, Session};

const HELP: &str = "打継 | Uchitsugi IME
  uchitsugi [--short] [--no-fix] [--raw] [--context prose|code|shell] [--trace] [--] KEYS
  uchitsugi --json   # 標準入力から 1 行 1 イベント、標準出力へ 1 行 1 応答
  uchitsugi          # 標準入力の各行を 1 打ずつ変換し、確定結果を出力";

// A tab-separated view of a Reply for the JDK-only Swing demo. Typed input
// and dictionary surfaces contain neither tabs nor newlines. The host owns paste.
fn write_view(output: &mut impl Write, reply: &Reply<'_>) -> io::Result<()> {
    let state = reply.state;
    write!(
        output,
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        state.revision,
        reply.handled,
        reply.cancelled,
        reply.commit.as_deref().unwrap_or(""),
        state.raw,
        state.preedit,
        state.selection[0],
        state.selection[1],
        state.options.raw,
        state.segments.len()
    )?;
    for segment in &state.segments {
        write!(
            output,
            "\n{}\t{}\t{}\t{}\t{:?}\t{}\t{}",
            segment.start,
            segment.end,
            segment.display_start,
            segment.display_end,
            segment.kind,
            segment.locked,
            segment.choices.join("\t")
        )?;
    }
    Ok(())
}

fn serve(mut session: Session, mut output: impl Write, view: bool) -> io::Result<()> {
    for line in io::stdin().lock().lines() {
        let line = line?;
        match serde_json::from_str::<Event>(&line) {
            Ok(event) if view => write_view(&mut output, &session.apply(event))?,
            Ok(event) => serde_json::to_writer(&mut output, &session.apply(event))?,
            Err(_) => output.write_all(br#"{"error":"invalid_event"}"#)?,
        }
        writeln!(output)?;
        output.flush()?;
    }
    Ok(())
}

fn replay(
    session: &mut Session,
    keys: &str,
    trace: bool,
    mut output: impl Write,
) -> io::Result<()> {
    if !keys.bytes().all(|b| (b' '..=b'~').contains(&b)) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "打鍵には印字可能な半角英数・記号を指定してください",
        ));
    }
    for key in keys.chars() {
        let update = session.key(key);
        if trace {
            writeln!(output, "{}\t{}", update.state.raw, update.state.preedit)?;
        }
    }
    let commit = session.apply(Event::Commit).commit.unwrap_or_default();
    if trace {
        write!(output, "確定\t")?;
    }
    writeln!(output, "{commit}")
}

fn run() -> io::Result<()> {
    let mut args = env::args().skip(1);
    let mut opts = Options::default();
    let mut context = Context::Prose;
    let (mut trace, mut json, mut literal) = (false, false, false);
    let mut keys = vec![];
    let mut view = false;
    let usage_error = || io::Error::new(io::ErrorKind::InvalidInput, HELP);
    while let Some(arg) = args.next() {
        if literal {
            keys.push(arg);
            continue;
        }
        match arg.as_str() {
            "--help" | "-h" => {
                println!("{HELP}");
                return Ok(());
            }
            "--context" => {
                context = match args.next().as_deref() {
                    Some("prose") => Context::Prose,
                    Some("code") => Context::Code,
                    Some("shell") => Context::Shell,
                    _ => return Err(usage_error()),
                }
            }
            "--trace" => trace = true,
            "--json" => json = true,
            "--view" => view = true,
            "--short" => opts.short = true,
            "--raw" => opts.raw = true,
            "--no-fix" => opts.fix = false,
            "--" => literal = true,
            value if value.starts_with('-') => return Err(usage_error()),
            _ => keys.push(arg),
        }
    }
    let mut session = Session::new(context, opts);
    let mut stdout = io::stdout().lock();
    if json || view {
        if trace || !keys.is_empty() {
            return Err(usage_error());
        }
        uchitsugi::warm_up();
        return serve(session, stdout, view);
    }
    if !keys.is_empty() {
        return replay(&mut session, &keys.join(" "), trace, stdout);
    }
    for line in io::stdin().lock().lines() {
        replay(&mut session, &line?, trace, &mut stdout)?;
        stdout.flush()?;
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
