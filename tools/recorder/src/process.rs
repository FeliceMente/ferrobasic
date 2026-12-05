//! Running a program with a time limit, capturing what it prints.

use std::io::{self, Read};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// How a program ended.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Run {
    /// The exit code; `None` if it was stopped (time limit) or killed.
    pub code: Option<i32>,
    pub timed_out: bool,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// Changes to the environment a program inherits: variables set, and
/// names removed. The default changes nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Environment {
    pub set: Vec<(String, String)>,
    pub remove: Vec<String>,
}

/// Runs the builder and Java. The real one starts processes; tests use a
/// fake.
pub trait Runner {
    /// Runs `program` with the environment it inherits changed by `env`.
    fn run_in(
        &self,
        program: &Path,
        args: &[String],
        dir: &Path,
        limit: Duration,
        env: &Environment,
    ) -> io::Result<Run>;

    /// Runs `program` in the environment it inherits.
    fn run(&self, program: &Path, args: &[String], dir: &Path, limit: Duration) -> io::Result<Run> {
        self.run_in(program, args, dir, limit, &Environment::default())
    }
}

/// Starts real processes.
pub struct Processes;

impl Runner for Processes {
    fn run_in(
        &self,
        program: &Path,
        args: &[String],
        dir: &Path,
        limit: Duration,
        env: &Environment,
    ) -> io::Result<Run> {
        let mut command = Command::new(program);
        for name in &env.remove {
            command.env_remove(name);
        }
        command.envs(env.set.iter().map(|(k, v)| (k, v)));
        let mut child = command
            .args(args)
            .current_dir(dir)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", program.display())))?;
        // Read both pipes while waiting, so a chatty program cannot block.
        let stdout = drain(child.stdout.take());
        let stderr = drain(child.stderr.take());
        let (code, timed_out) = wait(&mut child, limit)?;
        Ok(Run {
            code,
            timed_out,
            stdout: stdout.join().unwrap_or_default(),
            stderr: stderr.join().unwrap_or_default(),
        })
    }
}

fn drain(pipe: Option<impl Read + Send + 'static>) -> thread::JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut out = Vec::new();
        if let Some(mut pipe) = pipe {
            let _ = pipe.read_to_end(&mut out);
        }
        out
    })
}

fn wait(child: &mut Child, limit: Duration) -> io::Result<(Option<i32>, bool)> {
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok((status.code(), false));
        }
        if start.elapsed() >= limit {
            // It may have ended just now; either way it is gone afterwards.
            let _ = child.kill();
            child.wait()?;
            return Ok((None, true));
        }
        thread::sleep(Duration::from_millis(20));
    }
}
