//! Runs compilers and gives them temporary folders.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

/// The path of a tool, from an environment variable.
pub fn path(variable: &str) -> String {
    std::env::var(variable).unwrap_or_else(|_| panic!("set {variable} to the tool's path"))
}

/// Standard output then standard error, or the first error message.
pub fn run(path: &str, args: &[&str], input: &str) -> Result<String, String> {
    output(path, args, input).map_err(|text| first_error(&text))
}

/// Standard output then standard error, for success and for failure.
pub fn output(path: &str, args: &[&str], input: &str) -> Result<String, String> {
    let mut child = Command::new(path)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("cannot run {path}: {e}"));
    let mut stdin = child.stdin.take().expect("stdin is piped");
    if !input.is_empty() {
        let sent = stdin.write_all(input.as_bytes());
        sent.unwrap_or_else(|e| panic!("{path} closed its input: {e}"));
    }
    drop(stdin);
    let output = child.wait_with_output().expect("the tool did not exit");
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    match output.status.success() {
        true => Ok(text),
        false => Err(text),
    }
}

/// The first error message, without its file position.
fn first_error(text: &str) -> String {
    for line in text.lines() {
        let Some((_, rest)) = line.split_once("error") else {
            continue;
        };
        if let Some(message) = rest.trim_start().strip_prefix(':') {
            return message.trim().to_string();
        }
    }
    format!("no error line: {}", text.trim())
}

/// A folder that is removed on drop.
pub struct Folder(PathBuf);

impl Folder {
    pub fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let at = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("prober-{}-{at}", std::process::id());
        let path = std::env::temp_dir().join(name);
        std::fs::create_dir(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn file(&self, name: &str) -> String {
        let path = self.0.join(name);
        path.to_str().expect("the path is UTF-8").to_string()
    }

    /// Writes a file and returns its path.
    pub fn write(&self, name: &str, text: &str) -> String {
        let path = self.file(name);
        std::fs::write(&path, text).unwrap_or_else(|e| panic!("{path}: {e}"));
        path
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        if let Err(e) = std::fs::remove_dir_all(&self.0) {
            eprintln!("{}: {e}", self.0.display());
        }
    }
}

/// Runs `work` on each item, one thread per CPU. Keeps the order.
pub fn parallel<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let threads = std::thread::available_parallelism().expect("the CPU count is known");
    let next = AtomicUsize::new(0);
    let worker = || {
        let mut done = Vec::new();
        loop {
            let at = next.fetch_add(1, Ordering::Relaxed);
            let Some(item) = items.get(at) else {
                return done;
            };
            done.push((at, work(item)));
        }
    };
    let mut results = Vec::new();
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads.get()).map(|_| scope.spawn(worker)).collect();
        for handle in workers {
            results.extend(handle.join().expect("a probe thread panicked"));
        }
    });
    results.sort_by_key(|(at, _)| *at);
    results.into_iter().map(|(_, result)| result).collect()
}

#[cfg(test)]
mod tests {
    use super::first_error;

    #[test]
    fn the_first_error_loses_its_position() {
        for text in [
            "note\n<stdin>:2:1: error: bad\nx: error: worse",
            "ptxas m.ptx, line 4; error   : bad",
            "Build error soon\n[20.2.0] error: bad",
        ] {
            assert_eq!(first_error(text), "bad");
        }
    }
}
