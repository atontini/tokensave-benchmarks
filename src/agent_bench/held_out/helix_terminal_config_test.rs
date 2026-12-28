//! Held-out tests for the `helix-terminal-config` task, a part of the
//! refactoring in Helix commit `9cc912a6` ("tui: Refactor Config type handling
//! in backends"). Upstream has no tests for it. The tests compile with and
//! without the configuration argument, because the grader first runs them at
//! the unpatched revision.
#![cfg(unix)]

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fs;
use std::fs::File;
use std::io;
use std::io::{Read, Write};
use std::mem;
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::ptr;
use std::rc::Rc;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::thread;
use std::time::{Duration, Instant};

use helix_view::editor::Config as EditorConfig;
use helix_view::graphics::Rect;
use tempfile::TempDir;
use tui::backend::{Backend, CrosstermBackend, TestBackend};
use tui::terminal::{Config, Terminal, TerminalOptions, Viewport};

/// Without a configuration argument.
struct Plain;
/// With a configuration argument.
struct Configured;

/// A function that takes over the terminal or gives it back, in either form.
/// `Form` is inferred from the signature.
trait Handover<T, Form> {
    const PLAIN: bool;
    fn call(self, target: &mut T, config: Config) -> io::Result<()>;
}

impl<T, F: FnOnce(&mut T) -> io::Result<()>> Handover<T, Plain> for F {
    const PLAIN: bool = true;
    fn call(self, target: &mut T, _config: Config) -> io::Result<()> {
        self(target)
    }
}

impl<T, F: FnOnce(&mut T, Config) -> io::Result<()>> Handover<T, Configured> for F {
    const PLAIN: bool = false;
    fn call(self, target: &mut T, config: Config) -> io::Result<()> {
        self(target, config)
    }
}

fn is_plain<T, Form, F: Handover<T, Form>>(_function: F) -> bool {
    F::PLAIN
}

fn editor_config(mouse: bool) -> EditorConfig {
    EditorConfig {
        mouse,
        ..EditorConfig::default()
    }
}

/// Keeps what a backend writes to its terminal.
#[derive(Clone, Default)]
struct Output(Rc<RefCell<Vec<u8>>>);

impl Write for Output {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.borrow_mut().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A name without a terminfo entry. The output then does not depend on the
/// terminfo files of the machine.
const TERM: &str = "tokensave-held-out";

// The output of the unpatched revision.
const CLAIM: &str = "\x1b[?1049h\x1b[?1004h\x1b[?2004h\x1b[2J";
const MOUSE_ON: &str = "\x1b[?1000h\x1b[?1002h\x1b[?1003h\x1b[?1015h\x1b[?1006h";
const MOUSE_OFF: &str = "\x1b[?1006l\x1b[?1015l\x1b[?1003l\x1b[?1002l\x1b[?1000l";
const KEYBOARD_ON: &str = "\x1b[>5u";
const KEYBOARD_OFF: &str = "\x1b[<1u";
const RESET_CURSOR: &str = "\x1b[0 q";
const RESTORE: &str = "\x1b[?2004l\x1b[?1004l\x1b[?1049l";
/// The editor shows a block cursor before it gives the terminal back.
const BLOCK_CURSOR: &str = "\x1b[?25h\x1b[2 q";

/// The end of the backend's question about the keyboard, and the answers of a
/// terminal without and with the extended keyboard protocol.
const QUESTION: &str = "\x1b[c";
const PLAIN_KEYBOARD: &str = "\x1b[?62c";
const EXTENDED_KEYBOARD: &str = "\x1b[?0u\x1b[?62c";

/// The steps for [`steps_in_a_terminal`], separated by spaces.
const STEPS: &str = "HELD_OUT_STEPS";

/// Runs the steps with a real backend and prints the output of each one and
/// whether the terminal is in raw mode afterwards. The first step creates the
/// backend. Like the application, it passes the current configuration where a
/// function still asks for it.
#[test]
#[ignore = "started by the other tests in a terminal of its own"]
fn steps_in_a_terminal() {
    let steps = std::env::var(STEPS).unwrap();
    let mut steps = steps.split(' ');
    let mut mouse = steps.next() == Some("mouse");
    let output = Output::default();
    let mut terminal = Terminal::with_options(
        CrosstermBackend::new(output.clone(), &editor_config(mouse)),
        TerminalOptions {
            viewport: Viewport::fixed(Rect::new(0, 0, 10, 2)),
        },
    )
    .unwrap();
    for step in steps {
        let config = |mouse| Config {
            enable_mouse_capture: mouse,
        };
        match step {
            "claim" => Handover::call(Terminal::claim, &mut terminal, config(mouse)).unwrap(),
            "restore" => Handover::call(Terminal::restore, &mut terminal, config(mouse)).unwrap(),
            "mouse" | "no-mouse" => {
                mouse = step == "mouse";
                terminal.reconfigure(config(mouse)).unwrap();
            }
            other => panic!("unknown step {other}"),
        }
        let written = mem::take(&mut *output.0.borrow_mut());
        let raw = crossterm::terminal::is_raw_mode_enabled().unwrap();
        let line = described(step, raw, &String::from_utf8(written).unwrap());
        writeln!(io::stderr(), "{line}").unwrap();
    }
}

fn described(step: &str, raw: bool, output: &str) -> String {
    format!("step {step}: raw={raw} {output:?}")
}

/// Opens a pseudo-terminal and returns its controller and the terminal.
fn open_terminal() -> (File, File) {
    let (mut controller, mut terminal) = (-1, -1);
    let size = libc::winsize {
        ws_row: 24,
        ws_col: 80,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: the first two arguments point to integers that outlive the call,
    // the last one points to a valid size, and the function accepts null for
    // the others.
    let opened = unsafe {
        libc::openpty(
            &mut controller,
            &mut terminal,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::from_ref(&size).cast_mut(),
        )
    };
    assert_eq!(opened, 0, "{}", io::Error::last_os_error());
    for descriptor in [controller, terminal] {
        // SAFETY: `openpty` succeeded, so the descriptor is open. No child may
        // inherit it by accident.
        let set = unsafe { libc::fcntl(descriptor, libc::F_SETFD, libc::FD_CLOEXEC) };
        assert_eq!(set, 0, "{}", io::Error::last_os_error());
    }
    // SAFETY: both descriptors are open and nothing else owns them.
    unsafe { (File::from_raw_fd(controller), File::from_raw_fd(terminal)) }
}

/// Runs the steps in a process whose standard input is a new terminal, because
/// the backend changes the settings of its terminal.
fn run_steps(keyboard: &str, steps: &str) -> Vec<String> {
    let (mut controller, terminal) = open_terminal();
    // Without an answer the backend waits for two seconds and then goes on.
    controller.write_all(keyboard.as_bytes()).unwrap();
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "steps_in_a_terminal", "--ignored", "--nocapture"])
        .env(STEPS, steps)
        .env("TERM", TERM)
        .stdin(Stdio::from(terminal))
        .output()
        .unwrap();
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{errors}");
    let lines = errors.lines().filter(|line| line.starts_with("step "));
    lines.map(str::to_owned).collect()
}

#[test]
fn the_terminal_gets_the_same_output_with_a_fixed_configuration() {
    for (first, on, off) in [("mouse", MOUSE_ON, MOUSE_OFF), ("no-mouse", "", "")] {
        let claim = described("claim", true, &format!("{CLAIM}{on}"));
        let restore = described("restore", false, &format!("{RESET_CURSOR}{off}{RESTORE}"));
        assert_eq!(
            run_steps(
                PLAIN_KEYBOARD,
                &format!("{first} claim restore claim restore")
            ),
            [claim.clone(), restore.clone(), claim, restore]
        );
    }
    let claim = format!("{CLAIM}{MOUSE_ON}{KEYBOARD_ON}");
    let restore = format!("{RESET_CURSOR}{MOUSE_OFF}{KEYBOARD_OFF}{RESTORE}");
    assert_eq!(
        run_steps(EXTENDED_KEYBOARD, "mouse claim restore"),
        [
            described("claim", true, &claim),
            described("restore", false, &restore)
        ]
    );
}

#[test]
fn the_terminal_gets_the_same_output_after_a_configuration_change() {
    let claim = described("claim", true, CLAIM);
    let restore = described("restore", false, &format!("{RESET_CURSOR}{RESTORE}"));
    let mouse_claim = described("claim", true, &format!("{CLAIM}{MOUSE_ON}"));
    let mouse_restore = described(
        "restore",
        false,
        &format!("{RESET_CURSOR}{MOUSE_OFF}{RESTORE}"),
    );
    assert_eq!(
        run_steps(PLAIN_KEYBOARD, "mouse claim no-mouse restore claim restore"),
        [
            mouse_claim.clone(),
            described("no-mouse", true, MOUSE_OFF),
            restore.clone(),
            claim.clone(),
            restore,
        ]
    );
    assert_eq!(
        run_steps(PLAIN_KEYBOARD, "no-mouse claim mouse restore claim restore"),
        [
            claim,
            described("mouse", true, MOUSE_ON),
            mouse_restore.clone(),
            mouse_claim,
            mouse_restore,
        ]
    );
}

/// How long the editor may take for one step. It normally needs well under a
/// second.
const PATIENCE: Duration = Duration::from_secs(60);

/// Part of the first screen that the editor draws.
const DRAWN: &str = "[scratch]";

/// Written to the terminal by the test itself, to know when it has read
/// everything before it.
const MARK: &str = "<held-out mark>";

/// Beginnings of the sequences that take over the terminal or give it back.
/// The editor does not write them for anything else.
const SWITCHES: [&str; 11] = [
    "\x1b[?1049",
    "\x1b[?1004",
    "\x1b[?2004",
    "\x1b[?1000",
    "\x1b[?1002",
    "\x1b[?1003",
    "\x1b[?1015",
    "\x1b[?1006",
    "\x1b[>",
    "\x1b[<",
    RESET_CURSOR,
];

/// The settings of a terminal that raw mode changes.
type Settings = (
    libc::tcflag_t,
    libc::tcflag_t,
    libc::tcflag_t,
    libc::tcflag_t,
);

/// The real editor in a session of its own, with its own terminal and home
/// directory.
struct Editor {
    process: Child,
    controller: File,
    terminal: File,
    chunks: Receiver<Vec<u8>>,
    /// What the terminal got since the last call of [`Editor::output`].
    received: String,
    settings: Settings,
    home: TempDir,
}

impl Editor {
    /// Starts the editor and waits until it has drawn its first screen.
    fn start(mouse: bool) -> Self {
        let home = tempfile::tempdir().unwrap();
        fs::create_dir_all(home.path().join("config/helix")).unwrap();
        write_config(&home, mouse);
        let (controller, terminal) = open_terminal();
        let mut command = Command::new(env!("CARGO_BIN_EXE_hx"));
        command
            .current_dir(home.path())
            .env_clear()
            .env("TERM", TERM)
            .env("HOME", home.path())
            .env("XDG_CONFIG_HOME", home.path().join("config"))
            .env("XDG_CACHE_HOME", home.path().join("cache"))
            .env("XDG_DATA_HOME", home.path().join("data"))
            .stdin(terminal.try_clone().unwrap())
            .stdout(terminal.try_clone().unwrap())
            .stderr(terminal.try_clone().unwrap());
        // SAFETY: the closure only makes two system calls that are safe after
        // `fork`. Standard input is already the terminal.
        unsafe {
            command.pre_exec(|| {
                if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                    return Err(io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let settings = settings(&terminal);
        let process = command.spawn().unwrap();
        let (sender, chunks) = mpsc::channel();
        let mut reader = controller.try_clone().unwrap();
        // Ends when the test closes the terminal.
        thread::spawn(move || {
            let mut buffer = [0; 4096];
            while let Ok(length @ 1..) = reader.read(&mut buffer) {
                if sender.send(buffer[..length].to_vec()).is_err() {
                    break;
                }
            }
        });
        let mut editor = Self {
            process,
            controller,
            terminal,
            chunks,
            received: String::new(),
            settings,
            home,
        };
        editor.wait_for(QUESTION);
        editor.type_keys(PLAIN_KEYBOARD);
        editor.wait_for(DRAWN);
        editor
    }

    /// Waits until the terminal got the text.
    fn wait_for(&mut self, text: &str) {
        let deadline = Instant::now() + PATIENCE;
        while !self.received.contains(text) {
            let left = deadline.saturating_duration_since(Instant::now());
            match self.chunks.recv_timeout(left) {
                Ok(chunk) => self.received.push_str(&String::from_utf8_lossy(&chunk)),
                Err(error) => panic!("no {text:?} ({error}) in {:?}", self.received),
            }
        }
    }

    fn type_keys(&mut self, keys: &str) {
        self.controller.write_all(keys.as_bytes()).unwrap();
    }

    fn signal(&self, signal: libc::c_int) {
        // SAFETY: the process is a child that was not waited for, so its
        // number is still valid.
        let sent = unsafe { libc::kill(self.process.id() as libc::pid_t, signal) };
        assert_eq!(sent, 0, "{}", io::Error::last_os_error());
    }

    /// Suspends the editor and returns what the terminal got before.
    fn suspend(&mut self) -> String {
        self.signal(libc::SIGTSTP);
        let deadline = Instant::now() + PATIENCE;
        loop {
            let mut status = 0;
            let options = libc::WUNTRACED | libc::WNOHANG;
            // SAFETY: the process is a child and `status` outlives the call.
            let changed =
                unsafe { libc::waitpid(self.process.id() as libc::pid_t, &mut status, options) };
            if changed != 0 {
                assert!(
                    changed > 0 && libc::WIFSTOPPED(status),
                    "it did not stop: {status}"
                );
                return self.output();
            }
            assert!(Instant::now() < deadline, "it runs on: {:?}", self.received);
            thread::sleep(Duration::from_millis(5));
        }
    }

    /// Resumes the editor and waits until it has drawn its screen again.
    fn resume(&mut self) {
        self.signal(libc::SIGCONT);
        self.wait_for(DRAWN);
    }

    /// Quits the editor and returns what the terminal got before.
    fn quit(&mut self) -> String {
        self.type_keys(":q!\r");
        let deadline = Instant::now() + PATIENCE;
        loop {
            if let Some(status) = self.process.try_wait().unwrap() {
                assert!(status.success(), "{status}");
                return self.output();
            }
            assert!(Instant::now() < deadline, "it runs on: {:?}", self.received);
            thread::sleep(Duration::from_millis(5));
        }
    }

    /// Everything that the terminal got since the last call. The editor must
    /// have given the terminal back and not be running.
    fn output(&mut self) -> String {
        assert!(
            settings(&self.terminal) == self.settings,
            "it left raw mode on"
        );
        self.terminal.write_all(MARK.as_bytes()).unwrap();
        self.wait_for(MARK);
        mem::take(&mut self.received).replace(MARK, "")
    }
}

impl Drop for Editor {
    fn drop(&mut self) {
        // Neither fails in a way that matters if the editor already quit.
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

fn write_config(home: &TempDir, mouse: bool) {
    let config = format!("[editor]\nmouse = {mouse}\n");
    fs::write(home.path().join("config/helix/config.toml"), config).unwrap();
}

fn settings(terminal: &File) -> Settings {
    let mut settings = mem::MaybeUninit::<libc::termios>::uninit();
    // SAFETY: the descriptor is an open terminal, and the call fills in the
    // settings if it succeeds, which the assertion checks before they are read.
    let settings = unsafe {
        let read = libc::tcgetattr(terminal.as_raw_fd(), settings.as_mut_ptr());
        assert_eq!(read, 0, "{}", io::Error::last_os_error());
        settings.assume_init()
    };
    (
        settings.c_iflag,
        settings.c_oflag,
        settings.c_cflag,
        settings.c_lflag,
    )
}

/// The output must contain the parts in this order, and nothing else in it may
/// take over the terminal or give it back.
fn assert_switches(output: &str, parts: &[String]) {
    let mut rest = output;
    let mut between = Vec::new();
    for part in parts {
        let Some((before, after)) = rest.split_once(part.as_str()) else {
            panic!("no {part:?} in {rest:?}");
        };
        between.push(before);
        rest = after;
    }
    between.push(rest);
    for text in between {
        for switch in SWITCHES {
            assert!(!text.contains(switch), "one more {switch:?} in {output:?}");
        }
    }
}

fn editor_claim(mouse: bool) -> String {
    format!("{CLAIM}{}", if mouse { MOUSE_ON } else { "" })
}

fn editor_restore(mouse: bool) -> String {
    let mouse = if mouse { MOUSE_OFF } else { "" };
    format!("{BLOCK_CURSOR}{RESET_CURSOR}{mouse}{RESTORE}")
}

#[test]
fn the_editor_follows_an_option_change() {
    let mut editor = Editor::start(true);
    assert_switches(
        &editor.suspend(),
        &[editor_claim(true), editor_restore(true)],
    );
    editor.resume();
    editor.type_keys(":set mouse false\r");
    editor.wait_for(MOUSE_OFF);
    assert_switches(
        &editor.quit(),
        &[
            editor_claim(true),
            MOUSE_OFF.to_owned(),
            editor_restore(false),
        ],
    );
}

#[test]
fn the_editor_follows_a_new_configuration_file() {
    let mut editor = Editor::start(false);
    write_config(&editor.home, true);
    editor.signal(libc::SIGUSR1);
    editor.wait_for(MOUSE_ON);
    assert_switches(
        &editor.suspend(),
        &[
            editor_claim(false),
            MOUSE_ON.to_owned(),
            editor_restore(true),
        ],
    );
    editor.resume();
    assert_switches(&editor.quit(), &[editor_claim(true), editor_restore(true)]);
}

#[test]
fn taking_over_and_giving_back_need_no_configuration() {
    type Real = CrosstermBackend<Output>;
    let plain = [
        ("real claim", is_plain(<Real as Backend>::claim)),
        ("real restore", is_plain(<Real as Backend>::restore)),
        ("test claim", is_plain(<TestBackend as Backend>::claim)),
        ("test restore", is_plain(<TestBackend as Backend>::restore)),
        ("terminal claim", is_plain(Terminal::<Real>::claim)),
        ("terminal restore", is_plain(Terminal::<Real>::restore)),
    ];
    for (name, plain) in plain {
        assert!(plain, "{name}");
    }
}

/// A function in the source code.
struct Function {
    name: String,
    /// The signature without the return type.
    parameters: String,
    /// Empty for a declaration.
    body: String,
}

impl Function {
    /// Whether it has a parameter whose type is a configuration.
    fn takes_configuration(&self) -> bool {
        words(&self.parameters).any(|word| word.ends_with("Config"))
    }

    fn mentions(&self, names: &BTreeSet<String>) -> bool {
        words(&self.body).any(|word| names.contains(word))
    }
}

fn words(code: &str) -> impl Iterator<Item = &str> {
    code.split(|character: char| !character.is_alphanumeric() && character != '_')
}

/// The code without comments, unit test modules and the content of literals.
fn code(source: &str) -> String {
    let mut code = String::new();
    let mut rest = source;
    while let Some(first) = rest.chars().next() {
        let raw_quotes = rest
            .strip_prefix('r')
            .map(|raw| raw.trim_start_matches('#'));
        let starts_word = !code.ends_with(|last: char| last.is_alphanumeric() || last == '_');
        let length = if rest.starts_with("//") {
            rest.find('\n').unwrap_or(rest.len())
        } else if rest.starts_with("/*") {
            block_comment(rest)
        } else if starts_word && raw_quotes.is_some_and(|raw| raw.starts_with('"')) {
            let hashes = rest.len() - 1 - raw_quotes.unwrap().len();
            let end = format!("\"{}", "#".repeat(hashes));
            let start = hashes + 2;
            start + rest[start..].find(&end).unwrap() + end.len()
        } else if first == '"' {
            quoted(rest, '"')
        } else if first == '\'' && is_character(rest) {
            quoted(rest, '\'')
        } else {
            code.push(first);
            rest = &rest[first.len_utf8()..];
            continue;
        };
        code.push(' ');
        rest = &rest[length..];
    }
    while let Some(start) = code.find("#[cfg(test)]") {
        let open = start + code[start..].find(['{', ';']).unwrap();
        let end = open + block(&code[open..]).len();
        code.replace_range(start..end, "");
    }
    code
}

/// The length of a block comment, which can contain others.
fn block_comment(code: &str) -> usize {
    let mut depth = 0;
    let mut position = 0;
    loop {
        if code[position..].starts_with("/*") {
            depth += 1;
            position += 2;
        } else if code[position..].starts_with("*/") {
            depth -= 1;
            position += 2;
            if depth == 0 {
                return position;
            }
        } else {
            position += code[position..].chars().next().unwrap().len_utf8();
        }
    }
}

/// The length of a literal between two quotes.
fn quoted(code: &str, quote: char) -> usize {
    let mut escaped = false;
    for (position, character) in code.char_indices().skip(1) {
        if !escaped && character == quote {
            return position + 1;
        }
        escaped = !escaped && character == '\\';
    }
    panic!("a literal without an end");
}

/// Tells a character literal from a lifetime.
fn is_character(code: &str) -> bool {
    let mut characters = code.chars().skip(1);
    characters.next() == Some('\\') || characters.next() == Some('\'')
}

/// The code up to the brace that closes the first one, or its first character
/// if that is no brace.
fn block(code: &str) -> &str {
    let mut depth = 0;
    for (position, character) in code.char_indices() {
        match character {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return &code[..position + character.len_utf8()];
        }
    }
    panic!("a block without an end");
}

/// The functions in the Rust files of a directory of the workspace.
fn functions(directory: &str) -> Vec<Function> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut directories = vec![root.join(directory)];
    let mut functions = Vec::new();
    while let Some(directory) = directories.pop() {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                directories.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                let code = code(&fs::read_to_string(&path).unwrap());
                for (start, _) in code.match_indices("fn ") {
                    let before = code[..start].chars().next_back();
                    if !before.is_some_and(|before| before.is_alphanumeric() || before == '_') {
                        functions.push(function(&code[start + "fn ".len()..]));
                    }
                }
            }
        }
    }
    functions
}

/// Reads a function from its name on.
fn function(code: &str) -> Function {
    let name = words(code.trim_start()).next().unwrap().to_owned();
    // The length of an array type also follows a semicolon.
    let mut depth = 0;
    let end = code.find(|character| {
        match character {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            _ => {}
        }
        depth == 0 && matches!(character, '{' | ';')
    });
    let (signature, rest) = code.split_at(end.unwrap());
    Function {
        name,
        parameters: signature.split("->").next().unwrap().to_owned(),
        body: block(rest).trim_start_matches(';').to_owned(),
    }
}

/// The functions that take a configuration at the unpatched revision and must
/// keep it.
const KEEP_CONFIGURATION: [&str; 4] = ["new", "reconfigure", "from", "from_env_or_default"];

/// The old form must not live on under another name in the terminal library. A
/// function belongs to the two operations if it switches the terminal itself or
/// uses a function that does, by name and through any number of others. The
/// names in [`KEEP_CONFIGURATION`] never belong to them: a function that is
/// called `new` for another type says nothing about the backend's `new`.
#[test]
fn no_other_function_takes_a_configuration_to_switch_the_terminal() {
    let functions = functions("helix-tui/src");
    let mut switching: BTreeSet<String> = [
        "claim",
        "restore",
        "enable_raw_mode",
        "disable_raw_mode",
        "EnterAlternateScreen",
        "LeaveAlternateScreen",
    ]
    .map(str::to_owned)
    .into();
    loop {
        let known = switching.len();
        for function in &functions {
            let keeps = KEEP_CONFIGURATION.contains(&function.name.as_str());
            if !keeps && function.mentions(&switching) {
                switching.insert(function.name.clone());
            }
        }
        if switching.len() == known {
            break;
        }
    }
    let switching = functions
        .iter()
        .filter(|function| switching.contains(&function.name));
    let switching: Vec<_> = switching.collect();
    assert!(switching.len() >= 8, "found only {}", switching.len());
    for Function {
        name, parameters, ..
    } in switching
        .into_iter()
        .filter(|function| function.takes_configuration())
    {
        panic!("{name}: {parameters}");
    }
}

/// A caller that still builds a configuration compiles with a warning, and one
/// that passes it to `reconfigure` compiles without any.
#[test]
fn the_application_prepares_no_configuration() {
    let mut updates = 0;
    for function in functions("helix-term/src") {
        let body: String = function.body.split_whitespace().collect();
        updates += body.matches(".reconfigure(").count();
        let named = ["claim", "restore"]
            .iter()
            .any(|name| function.name.contains(name));
        let calls = [
            "terminal.claim(",
            "terminal.restore(",
            "claim_term(",
            "restore_term(",
        ];
        if named || calls.iter().any(|call| body.contains(call)) {
            assert!(!function.takes_configuration(), "{}", function.name);
            for source in ["config.load()", ".config()", ".reconfigure("] {
                assert!(!body.contains(source), "{} uses {source}", function.name);
            }
        }
    }
    // After an option change and after a new configuration file.
    assert!((1..=2).contains(&updates), "{updates} calls of reconfigure");
}
