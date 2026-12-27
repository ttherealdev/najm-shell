//! Is this the user's password? PAM knows, and may take its time to say so.

use super::News;
use crate::act::Act;
use crate::lock::Do;
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use zeroize::Zeroizing;

type Handle = c_void;
#[repr(C)]
struct Message {
    style: c_int,
    text: *const c_char,
}
#[repr(C)]
struct Response {
    text: *mut c_char,
    code: c_int,
}
#[repr(C)]
struct Conversation {
    ask: extern "C" fn(c_int, *const *const Message, *mut *mut Response, *mut c_void) -> c_int,
    about: *mut c_void,
}
#[link(name = "pam")]
unsafe extern "C" {
    fn pam_start(service: *const c_char, user: *const c_char, talk: *const Conversation, handle: *mut *mut Handle) -> c_int;
    fn pam_authenticate(handle: *mut Handle, flags: c_int) -> c_int;
    fn pam_end(handle: *mut Handle, status: c_int) -> c_int;
}
const SUCCESS: c_int = 0;
const BUFFER_ERROR: c_int = 5;
const CONVERSATION_ERROR: c_int = 19;
const PROMPT_SECRET: c_int = 1;
const ERROR: c_int = 3;
/// More questions than this at once is not a conversation (PAM_MAX_NUM_MSG)
const MOST: c_int = 32;

struct Talk {
    password: Zeroizing<Secret>,
    said: String,
}
/// A C string: bytes with a zero at the end, wiped when they are done with
#[derive(Default)]
struct Secret(Vec<u8>);
impl zeroize::Zeroize for Secret {
    fn zeroize(&mut self) {
        self.0.zeroize();
    }
}

extern "C" fn answer(n: c_int, messages: *const *const Message, answers: *mut *mut Response, about: *mut c_void) -> c_int {
    if !(1..=MOST).contains(&n) || messages.is_null() || answers.is_null() || about.is_null() {
        return CONVERSATION_ERROR;
    }
    // PAM frees what it gets, so it has to come from malloc
    unsafe {
        let talk = &mut *(about as *mut Talk);
        let all = libc::calloc(n as usize, size_of::<Response>()) as *mut Response;
        if all.is_null() {
            return BUFFER_ERROR;
        }
        for i in 0..n as usize {
            let m = &**messages.add(i);
            match m.style {
                PROMPT_SECRET => (*all.add(i)).text = libc::strdup(talk.password.0.as_ptr().cast()),
                ERROR if !m.text.is_null() => talk.said = CStr::from_ptr(m.text).to_string_lossy().into_owned(),
                _ => {}
            }
        }
        *answers = all;
    }
    SUCCESS
}

/// `Ok(false)` is a wrong password; an error is that nobody could tell
fn check(service: &str, user: &str, password: &str) -> Result<bool, String> {
    let bad = |_| "a name with a zero in it".to_string();
    let (service, user) = (CString::new(service).map_err(bad)?, CString::new(user).map_err(bad)?);
    let mut bytes = Vec::with_capacity(password.len() + 1);
    bytes.extend(password.bytes().take_while(|b| *b != 0));
    bytes.push(0);
    let mut talk = Talk { password: Zeroizing::new(Secret(bytes)), said: String::new() };
    let conversation = Conversation { ask: answer, about: (&raw mut talk).cast() };
    let mut handle = std::ptr::null_mut();
    unsafe {
        if pam_start(service.as_ptr(), user.as_ptr(), &conversation, &mut handle) != SUCCESS || handle.is_null() {
            return Err("PAM doesn't start".into());
        }
        let status = pam_authenticate(handle, 0);
        pam_end(handle, status);
        match status {
            SUCCESS => Ok(true),
            _ if !talk.said.is_empty() => Err(talk.said),
            _ => Ok(false),
        }
    }
}

pub fn user() -> String {
    // the environment can say anything; the system knows whose session this is
    let entry = unsafe { libc::getpwuid(libc::getuid()) };
    if entry.is_null() {
        return std::env::var("USER").unwrap_or_default();
    }
    unsafe { CStr::from_ptr((*entry).pw_name) }.to_string_lossy().into_owned()
}

/// Ask for the password in the terminal and say whether the lock screen would take it. Nothing is locked.
pub fn rehearse() -> anyhow::Result<()> {
    use std::io::{IsTerminal, Write};
    anyhow::ensure!(std::io::stdin().is_terminal(), "this asks for your password, so it needs a terminal");
    print!("Password of {} (nothing is locked): ", user());
    std::io::stdout().flush()?;
    // SAFETY: plain calls on our own terminal; `was` is filled in before it is read
    let was = unsafe {
        let mut was: libc::termios = std::mem::zeroed();
        anyhow::ensure!(libc::tcgetattr(0, &mut was) == 0, "this terminal can't hide what is typed");
        let quiet = libc::termios { c_lflag: was.c_lflag & !libc::ECHO, ..was };
        libc::tcsetattr(0, libc::TCSANOW, &quiet);
        was
    };
    let mut line = Zeroizing::new(String::new());
    let read = std::io::stdin().read_line(&mut line);
    unsafe { libc::tcsetattr(0, libc::TCSANOW, &was) };
    println!();
    read?;
    match check("login", &user(), line.trim_end_matches(['\n', '\r'])) {
        Ok(true) => println!("Right. The lock screen of the Rust shell will let you in."),
        Ok(false) => println!("Wrong password. If you are sure it was right, don't lock with the Rust shell yet."),
        Err(e) => println!("It couldn't be checked: {e}. Don't lock with the Rust shell yet."),
    }
    Ok(())
}

pub fn ask(password: Zeroizing<String>, news: News) {
    std::thread::spawn(move || {
        let answer = check("login", &user(), &password);
        drop(password);
        news.send(Act::Lock(Do::Checked(answer)));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_every_question_and_no_nonsense() {
        let mut talk = Talk { password: Zeroizing::new(Secret(b"secret\0".to_vec())), said: String::new() };
        let messages = [Message { style: PROMPT_SECRET, text: c"Password: ".as_ptr() }, Message { style: ERROR, text: c"Account paused".as_ptr() }];
        let list = [&raw const messages[0], &raw const messages[1]];
        let mut answers = std::ptr::null_mut();
        let about = (&raw mut talk).cast();
        assert_eq!(answer(2, list.as_ptr(), &mut answers, about), SUCCESS);
        unsafe {
            assert_eq!(CStr::from_ptr((*answers).text), c"secret");
            assert!((*answers.add(1)).text.is_null());
            libc::free((*answers).text.cast());
            libc::free(answers.cast());
        }
        assert_eq!(talk.said, "Account paused");
        assert_eq!(answer(0, list.as_ptr(), &mut answers, about), CONVERSATION_ERROR);
        assert_eq!(answer(MOST + 1, list.as_ptr(), &mut answers, about), CONVERSATION_ERROR);
    }
}
