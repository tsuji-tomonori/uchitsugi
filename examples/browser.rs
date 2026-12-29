//! Single-tab, import-free WebAssembly bridge for the offline trial.
//! A fixed command buffer accepts the same small JSON events as the CLI.
//! Replies and user data never cross a process or system API boundary here.
use std::cell::RefCell;
use uchitsugi::{Event, Session};

const COMMAND_SIZE: usize = 512;

struct Trial {
    editor: Session,
    input: [u8; COMMAND_SIZE],
    response: Vec<u8>,
}

impl Trial {
    fn dispatch(&mut self, len: usize) {
        self.response.clear();
        let Some(command) = self
            .input
            .get(..len)
            .and_then(|s| serde_json::from_slice::<Event>(s).ok())
        else {
            self.response
                .extend_from_slice(br#"{"error":"invalid_event"}"#);
            return;
        };
        if self.editor.state().raw.len() >= 512
            && matches!(&command, Event::Key { key } if key.len() == 1)
            && self.editor.state().anchor == self.editor.state().cursor
        {
            self.response.extend_from_slice(br#"{"error":"limit"}"#);
            return;
        }
        let reply = self.editor.apply(command);
        serde_json::to_writer(&mut self.response, &reply).expect("serializable reply");
    }
}

thread_local! {
    static TRIAL: RefCell<Trial> = RefCell::new(Trial {
        editor: Session::default(),
        input: [0; COMMAND_SIZE],
        response: Vec::new(),
    });
}

// The script copies a single event into this memory before calling
// trial_event, and copies its reply before issuing another event. Pointers
// are offsets into this module's private WebAssembly memory, never DOM data.
#[no_mangle]
pub extern "C" fn trial_input() -> *mut u8 {
    TRIAL.with_borrow_mut(|t| t.input.as_mut_ptr())
}

#[no_mangle]
pub extern "C" fn trial_event(len: usize) -> *const u8 {
    TRIAL.with_borrow_mut(|t| {
        t.dispatch(len);
        t.response.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn trial_length() -> usize {
    TRIAL.with_borrow(|t| t.response.len())
}

#[test]
fn one_event_per_command_and_no_output_on_protected_input() {
    use serde_json::{json, Value};
    let send = |v: Value| {
        let bytes = serde_json::to_vec(&v).unwrap();
        TRIAL.with_borrow_mut(|t| t.input[..bytes.len()].copy_from_slice(&bytes));
        trial_event(bytes.len());
        let n = trial_length();
        TRIAL.with_borrow(|t| {
            assert_eq!(n, t.response.len());
            serde_json::from_slice::<Value>(&t.response).unwrap()
        })
    };
    assert!(!trial_input().is_null());
    for c in "lamdba".chars() {
        send(json!({"op":"key","key":c}));
    }
    assert_eq!(send(json!({"op":"commit"}))["commit"], "AWS Lambda");
    send(json!({"op":"focus","context":"protected"}));
    assert_eq!(send(json!({"op":"key","key":"x"}))["raw"], "");
    assert_eq!(send(json!({"bad":"x"})), json!({"error":"invalid_event"}));
    trial_event(usize::MAX);
    assert_eq!(trial_length(), br#"{"error":"invalid_event"}"#.len());
}
