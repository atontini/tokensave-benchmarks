//! Held-out tests for the `helix-terminal-config` task, a part of the
//! refactoring in Helix commit `9cc912a6` ("tui: Refactor Config type handling
//! in backends"). Upstream has no tests for it. The tests compile with and
//! without the configuration argument, because the grader first runs them at
//! the unpatched revision.
#![cfg(unix)]

use std::cell::RefCell;
use std::fs;
use std::fs::File;
use std::io;
use std::io::Write;
use std::os::fd::FromRawFd;
use std::path::Path;
use std::process::{Command, Stdio};
use std::ptr;
use std::rc::Rc;

use helix_view::editor::Config as EditorConfig;
use helix_view::graphics::Rect;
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

/// The steps for [`steps_in_a_terminal`], separated by spaces.
const STEPS: &str = "HELD_OUT_STEPS";

/// Terminal modes that taking over and giving back switch on and off.
const MODES: [(&str, &str); 4] = [
    ("screen", "\x1b[?1049"),
    ("focus", "\x1b[?1004"),
    ("paste", "\x1b[?2004"),
    ("mouse", "\x1b[?1000"),
];

/// The modes that the output switches, in order, such as `+screen -mouse`.
fn modes(output: &str) -> String {
    let mut found: Vec<(usize, String)> = Vec::new();
    for (name, prefix) in MODES {
        for (start, _) in output.match_indices(prefix) {
            match output[start + prefix.len()..].chars().next() {
                Some('h') => found.push((start, format!("+{name}"))),
                Some('l') => found.push((start, format!("-{name}"))),
                _ => {}
            }
        }
    }
    found.sort();
    let names: Vec<String> = found.into_iter().map(|(_, name)| name).collect();
    names.join(" ")
}

/// Runs the steps with a real backend and prints the modes that each one
/// switches. The first step creates the backend. Like the application, it
/// passes the current configuration where a function still asks for it.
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
        let config = || Config::from(editor_config(mouse));
        match step {
            "claim" => Handover::call(Terminal::claim, &mut terminal, config()).unwrap(),
            "restore" => Handover::call(Terminal::restore, &mut terminal, config()).unwrap(),
            "mouse" | "no-mouse" => {
                mouse = step == "mouse";
                let config = Config::from(editor_config(mouse));
                terminal.reconfigure(config).unwrap();
            }
            other => panic!("unknown step {other}"),
        }
        let written = std::mem::take(&mut *output.0.borrow_mut());
        let modes = modes(&String::from_utf8_lossy(&written));
        writeln!(io::stderr(), "step {step}: {modes}").unwrap();
    }
}

/// Runs the steps in a process whose standard input is a new terminal, because
/// the backend changes the settings of its terminal.
fn run_steps(steps: &str) -> Vec<String> {
    let (mut controller, mut terminal) = (-1, -1);
    // SAFETY: the first two arguments point to integers that outlive the call,
    // and the function accepts null for the others.
    let opened = unsafe {
        libc::openpty(
            &mut controller,
            &mut terminal,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };
    assert_eq!(opened, 0, "{}", io::Error::last_os_error());
    // SAFETY: `openpty` succeeded, so both descriptors are open and nothing
    // else owns them.
    let (mut controller, terminal) =
        unsafe { (File::from_raw_fd(controller), File::from_raw_fd(terminal)) };
    // Answers the backend's question about the keyboard. Without an answer it
    // waits for two seconds and then goes on.
    controller.write_all(b"\x1b[?62c").unwrap();
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "steps_in_a_terminal", "--ignored", "--nocapture"])
        .env(STEPS, steps)
        .env("TERM", "xterm")
        .stdin(Stdio::from(terminal))
        .output()
        .unwrap();
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{errors}");
    errors
        .lines()
        .filter_map(|line| line.strip_prefix("step "))
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_terminal_gets_the_same_output_with_a_fixed_configuration() {
    assert_eq!(
        run_steps("mouse claim restore claim restore"),
        [
            "claim: +screen +focus +paste +mouse",
            "restore: -mouse -paste -focus -screen",
            "claim: +screen +focus +paste +mouse",
            "restore: -mouse -paste -focus -screen",
        ]
    );
    assert_eq!(
        run_steps("no-mouse claim restore claim restore"),
        [
            "claim: +screen +focus +paste",
            "restore: -paste -focus -screen",
            "claim: +screen +focus +paste",
            "restore: -paste -focus -screen",
        ]
    );
}

#[test]
fn the_terminal_gets_the_same_output_after_a_configuration_change() {
    assert_eq!(
        run_steps("mouse claim no-mouse restore claim restore"),
        [
            "claim: +screen +focus +paste +mouse",
            "no-mouse: -mouse",
            "restore: -paste -focus -screen",
            "claim: +screen +focus +paste",
            "restore: -paste -focus -screen",
        ]
    );
    assert_eq!(
        run_steps("no-mouse claim mouse restore claim restore"),
        [
            "claim: +screen +focus +paste",
            "mouse: +mouse",
            "restore: -mouse -paste -focus -screen",
            "claim: +screen +focus +paste +mouse",
            "restore: -mouse -paste -focus -screen",
        ]
    );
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

/// The source without line comments. No block comment or string in the two
/// source directories holds a function that the tests look for.
fn code(path: &Path) -> String {
    let source = fs::read_to_string(path).unwrap();
    let lines = source.lines().map(|line| line.split("//").next().unwrap());
    lines.collect::<Vec<_>>().join("\n")
}

/// Signature and body of every function whose name contains `claim` or
/// `restore`, in the sources of the terminal library and the application.
fn handover_functions() -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut directories = vec![root.join("helix-tui/src"), root.join("helix-term/src")];
    let mut functions = Vec::new();
    while let Some(directory) = directories.pop() {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                directories.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                let code = code(&path);
                for (start, _) in code.match_indices("fn ") {
                    let rest = &code[start..];
                    let name = rest["fn ".len()..].split(['(', '<']).next().unwrap();
                    if name.contains("claim") || name.contains("restore") {
                        functions.push(split_function(rest));
                    }
                }
            }
        }
    }
    functions
}

/// Splits a function into its signature and its body, which is empty for a
/// declaration.
fn split_function(code: &str) -> (String, String) {
    let end = code.find(['{', ';']).unwrap();
    let (signature, rest) = code.split_at(end);
    let mut depth = 0;
    let mut body = String::new();
    for character in rest.chars() {
        match character {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        body.push(character);
        if depth == 0 {
            break;
        }
    }
    (signature.to_owned(), body)
}

/// The old form must not live on under another name.
#[test]
fn no_similar_function_takes_a_configuration() {
    let functions = handover_functions();
    assert!(functions.len() >= 8, "found only {}", functions.len());
    for (signature, _) in functions {
        assert!(!signature.contains("onfig"), "{signature}");
    }
}

/// A caller that still builds a configuration compiles with a warning.
#[test]
fn the_application_prepares_no_configuration() {
    for (signature, body) in handover_functions() {
        let body: String = body.split_whitespace().collect();
        assert!(!body.contains("config.load()"), "{signature}");
    }
}
