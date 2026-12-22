//! Runs clang on source text and returns its assembly or its error.

use std::io::Write;
use std::process::{Command, Stdio};

const TARGET: &str = "--target=amdgcn-amd-amdhsa";

pub struct Clang {
    path: String,
}

impl Clang {
    pub fn new(path: String) -> Self {
        Self { path }
    }

    /// The LLVM version, as `22.1.8`.
    pub fn version(&self) -> String {
        let out = self.run(&["-dumpversion"], "");
        out.expect("clang -dumpversion failed").trim().to_string()
    }

    /// Every chip the compiler names, without the generic targets.
    pub fn chips(&self) -> Vec<String> {
        let output = Command::new(&self.path)
            .args([TARGET, "--print-supported-cpus"])
            .output()
            .unwrap_or_else(|e| panic!("cannot run {}: {e}", self.path));
        let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
        text.push_str(&String::from_utf8_lossy(&output.stderr));
        let mut chips = Vec::new();
        for line in text.lines() {
            let word = line.trim();
            if word.starts_with("gfx") && !word.contains('-') {
                chips.push(word.to_string());
            }
        }
        assert!(!chips.is_empty(), "clang lists no amdgcn chips:\n{text}");
        chips
    }

    /// Compiles to assembly. This runs instruction selection.
    pub fn assembly(&self, chip: &str, flags: &[&str], source: &str) -> Result<String, String> {
        let cpu = format!("-mcpu={chip}");
        let mut args = vec![TARGET, &cpu, "-nogpulib", "-O2", "-fno-crash-diagnostics"];
        args.extend_from_slice(flags);
        args.extend_from_slice(&["-x", "c", "-S", "-o", "-", "-"]);
        self.run(&args, source)
    }

    fn run(&self, args: &[&str], source: &str) -> Result<String, String> {
        let mut child = Command::new(&self.path)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("cannot run {}: {e}", self.path));
        let mut stdin = child.stdin.take().expect("stdin is piped");
        stdin
            .write_all(source.as_bytes())
            .expect("clang closed stdin");
        drop(stdin);
        let output = child.wait_with_output().expect("clang did not exit");
        if output.status.success() {
            return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
        }
        Err(first_error(&String::from_utf8_lossy(&output.stderr)))
    }
}

/// The first error message, without its file position.
fn first_error(stderr: &str) -> String {
    for line in stderr.lines() {
        if let Some((_, message)) = line.split_once("error: ") {
            return message.trim().to_string();
        }
    }
    format!("no error line: {}", stderr.trim())
}
