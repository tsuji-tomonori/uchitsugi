//! A Linux-only negative-capability test. No seccomp or other OS code in the engine.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod audit {
    use libc::*;
    use serde::Deserialize;
    use std::os::unix::process::ExitStatusExt;
    use std::process::Command;
    use uchitsugi::{Context, Event, Options, Session};

    #[derive(Deserialize)]
    struct Case {
        keys: String,
        context: Context,
        options: Options,
        expected: String,
    }

    // After setup the isolated child has no open/read/write, socket, IPC,
    // exec, or process creation syscalls. Even stdout is unavailable.
    fn confine() {
        let mut rules = vec![sock_filter {
            code: (BPF_LD | BPF_W | BPF_ABS) as u16,
            jt: 0,
            jf: 0,
            k: 0,
        }];
        let accept = sock_filter {
            code: BPF_RET as u16,
            jt: 0,
            jf: 0,
            k: SECCOMP_RET_ALLOW,
        };
        for call in [
            SYS_brk,
            SYS_mmap,
            SYS_mremap,
            SYS_munmap,
            SYS_madvise,
            SYS_mprotect,
            SYS_exit,
            SYS_exit_group,
            SYS_futex,
            SYS_clock_gettime,
            SYS_getrandom,
            SYS_rt_sigreturn,
            SYS_sigaltstack,
            SYS_getpid,
            SYS_gettid,
            SYS_sched_yield,
        ] {
            rules.push(sock_filter {
                code: (BPF_JMP | BPF_JEQ | BPF_K) as u16,
                jt: 0,
                jf: 1,
                k: call as u32,
            });
            rules.push(accept);
        }
        rules.push(sock_filter {
            k: SECCOMP_RET_KILL_PROCESS,
            ..accept
        });
        let prog = sock_fprog {
            len: rules.len() as u16,
            filter: rules.as_mut_ptr(),
        };
        // SAFETY: this is a fresh single-threaded test child. Linux copies
        // the BPF program during prctl and does not keep our pointers.
        unsafe {
            assert_eq!(
                setrlimit(
                    RLIMIT_CORE,
                    &rlimit {
                        rlim_cur: 0,
                        rlim_max: 0
                    }
                ),
                0
            );
            assert_eq!(prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0), 0);
            assert_eq!(prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, &prog), 0);
        }
    }

    fn check() -> bool {
        let cases: Vec<Case> = serde_json::from_str(include_str!("../tests/cases.json")).unwrap();
        for case in cases {
            let mut s = Session::new(case.context, case.options);
            for key in case.keys.chars() {
                s.key(key);
            }
            if s.apply(Event::Commit).commit.as_deref() != Some(&case.expected) {
                return false;
            }
        }
        for (input, expected) in [
            ("gcpdebigquerywotsukau.", "Google CloudでBigQueryを使う。"),
            ("ocideokewotsukau.", "OCIでOCI Kubernetes Engineを使う。"),
            (
                "azurefunctionsdecosmosdbwotsukau",
                "Azure FunctionsでAzure Cosmos DBを使う",
            ),
            ("iso27001", "ISO/IEC 27001"),
            ("chuushoukoubungiwotsukuru.", "抽象構文木を作る。"),
            ("jitenshadeekiniiku.", "自転車で駅に行く。"),
        ] {
            let mut s = Session::default();
            for key in input.chars() {
                s.key(key);
            }
            if s.apply(Event::Commit).commit.as_deref() != Some(expected) {
                return false;
            }
        }
        let mut s = Session::default();
        for key in "lamdba".chars() {
            s.key(key);
        }
        if s.apply(Event::Choose {
            revision: 0,
            segment: 0,
            choice: 1,
        })
        .handled
        {
            return false;
        }
        s.key("Backspace");
        s.key("F10");
        s.key("Escape");
        s.apply(Event::Focus {
            context: Context::Protected,
        });
        !s.key("a").handled && s.state().raw.is_empty() && s.state().segments.is_empty()
    }

    pub fn run() {
        match std::env::args().nth(1).as_deref() {
            Some("control") => {
                confine();
                // A harmless open must kill this separate negative control.
                let _ = std::fs::File::open("/dev/null");
                std::process::exit(2);
            }
            Some("check") => {
                confine();
                let success = check();
                // SAFETY: no post-test output or file cleanup is permitted.
                unsafe { _exit(if success { 0 } else { 1 }) }
            }
            _ => {
                let child = |arg| {
                    Command::new(std::env::current_exe().unwrap())
                        .arg(arg)
                        .status()
                        .unwrap()
                };
                assert_eq!(
                    child("control").signal(),
                    Some(SIGSYS),
                    "seccomp が機能していません"
                );
                let status = child("check");
                assert!(status.success(), "通信・ファイル禁止下の試験失敗 {status}");
                println!(
                    "Linux x86_64 seccomp OK（対照試験、初期化、全68件、追加6件、候補拒否、取消、保護欄）"
                );
            }
        }
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn main() {
    audit::run()
}

#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
fn main() {
    eprintln!("この試験には Linux x86_64 が必要です");
    std::process::exit(2);
}
