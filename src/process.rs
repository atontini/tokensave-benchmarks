//! External commands that stop with the runner.
//!
//! Every command leads its own process group. Dropping the future or the guard
//! kills the group, so an interrupted run leaves no descendants behind, except
//! those that moved to a group of their own, for example with `setsid`. Only the
//! sandbox of the agent pilot also ends those.

use std::process::{Command, Output, Stdio};
use std::time::Duration;

use tokio::process::Child;
use tokio::time;

/// Limit for one step of an external CLI, such as indexing a large repository.
pub(crate) const STEP_DEADLINE: Duration = Duration::from_secs(3600);

/// Kills the process group with this leader when dropped.
pub(crate) struct ProcessGroup(Option<u32>);

impl ProcessGroup {
    pub(crate) fn kill(&mut self) {
        let Some(leader) = self.0.take() else {
            return;
        };
        #[cfg(unix)]
        if let Ok(leader) = i32::try_from(leader) {
            use nix::sys::signal::{killpg, Signal};
            // The group no longer exists when every member has exited.
            let _ = killpg(nix::unistd::Pid::from_raw(leader), Signal::SIGKILL);
        }
        #[cfg(not(unix))]
        let _ = leader;
    }
}

impl Drop for ProcessGroup {
    fn drop(&mut self) {
        self.kill();
    }
}

/// Starts a command as the leader of a new process group.
pub(crate) fn spawn(mut command: Command) -> Result<(Child, ProcessGroup), String> {
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let program = command.get_program().to_string_lossy().into_owned();
    let child = tokio::process::Command::from(command)
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| format!("spawn {program}: {error}"))?;
    let group = ProcessGroup(child.id());
    Ok((child, group))
}

/// Runs a command without input and captures its output, whatever its status.
pub(crate) async fn output(command: Command, deadline: Duration) -> Result<Output, String> {
    output_reading(command, Stdio::null(), deadline).await
}

/// As [`output`], with `input` as standard input.
pub(crate) async fn output_reading(
    mut command: Command,
    input: Stdio,
    deadline: Duration,
) -> Result<Output, String> {
    let program = command.get_program().to_string_lossy().into_owned();
    command
        .stdin(input)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let (child, _group) = spawn(command)?;
    time::timeout(deadline, child.wait_with_output())
        .await
        .map_err(|_| format!("{program} timed out"))?
        .map_err(|error| format!("wait for {program}: {error}"))
}

#[cfg(all(test, unix))]
pub(crate) mod tests {
    use super::*;

    /// Whether a process of the group is running. Zombies do not count.
    pub(crate) fn group_is_alive(group: i32) -> bool {
        let output = Command::new("ps")
            .args(["-A", "-o", "pgid=", "-o", "stat="])
            .output()
            .expect("ps is available on every tested Unix system");
        assert!(output.status.success(), "ps failed: {output:?}");
        let group = group.to_string();
        String::from_utf8_lossy(&output.stdout).lines().any(|line| {
            let mut fields = line.split_whitespace();
            fields.next() == Some(group.as_str())
                && fields.next().is_some_and(|state| !state.starts_with('Z'))
        })
    }

    /// Waits until no live process is left in the group.
    pub(crate) async fn assert_group_exits(group: i32) {
        for _ in 0..200 {
            if !group_is_alive(group) {
                return;
            }
            time::sleep(Duration::from_millis(10)).await;
        }
        panic!("process group {group} is still running");
    }

    fn shell(script: &str) -> Command {
        let mut command = Command::new("sh");
        command.args(["-c", script]);
        command
    }

    #[tokio::test]
    async fn output_is_captured_for_any_status() -> Result<(), String> {
        let output = output(shell("echo out; echo err >&2; exit 3"), STEP_DEADLINE).await?;
        assert_eq!(output.status.code(), Some(3));
        assert_eq!(
            (&output.stdout[..], &output.stderr[..]),
            (&b"out\n"[..], &b"err\n"[..])
        );
        Ok(())
    }

    #[tokio::test]
    async fn cancellation_and_timeouts_kill_descendants() -> Result<(), Box<dyn std::error::Error>>
    {
        let scratch = tempfile::tempdir()?;
        let leader = scratch.path().join("leader");
        // The background process does not hold the captured pipes.
        let script = format!(
            "sleep 60 >/dev/null 2>&1 & echo $$ > {0}.new; mv {0}.new {0}; wait",
            leader.display()
        );
        for cancel in [true, false] {
            let mut running = Box::pin(output(shell(&script), Duration::from_secs(1)));
            let group = loop {
                tokio::select! {
                    result = &mut running => return Err(format!("exited early: {result:?}").into()),
                    () = time::sleep(Duration::from_millis(5)) => {}
                }
                if let Ok(pid) = std::fs::read_to_string(&leader) {
                    break pid.trim().parse()?;
                }
            };
            assert!(group_is_alive(group));
            if cancel {
                drop(running);
            } else {
                assert_eq!(running.await.err().as_deref(), Some("sh timed out"));
            }
            assert_group_exits(group).await;
            std::fs::remove_file(&leader)?;
        }
        Ok(())
    }
}
