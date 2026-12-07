//! A conformance test as a console project: the project file the recorder
//! builds with the original toolchain, and that FerroBASIC's harnesses load
//! a test of several modules from, so that both build the same project.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::Program;

/// The project file for a test's code: a console header, then the main
/// module. The code is kept byte for byte (an existing module header is
/// dropped), after the project attributes a new console project starts
/// with; `MergeLibraries` makes the jar run on its own. `modules` names the
/// test's other modules, each a `<Name>.bas` beside the project file: one
/// `Module<k>=<Name>` line each, in the order given, where the IDE's sorted
/// header puts them (`docs/spec/project-files.md`).
pub fn project_file(code: &str, modules: &[&str]) -> String {
    let code = match code.split_once("@EndOfDesignText@") {
        Some((_, rest)) => rest
            .strip_prefix("\r\n")
            .or(rest.strip_prefix('\n'))
            .unwrap_or(rest),
        None => code,
    };
    let nl = if code.contains("\r\n") { "\r\n" } else { "\n" };
    let module_lines = modules
        .iter()
        .enumerate()
        .map(|(i, name)| format!("Module{}={name}", i + 1));
    let count = format!("NumberOfModules={}", modules.len());
    let header: Vec<String> = [
        "AppType=StandardJava",
        "Build1=Default,b4j.example",
        "Group=Default Group",
        "Library1=jcore",
    ]
    .into_iter()
    .map(String::from)
    .chain(module_lines)
    .chain(
        [
            "NumberOfFiles=0",
            "NumberOfLibraries=1",
            &count,
            "Version=10",
            "@EndOfDesignText@",
            "#Region Project Attributes",
            "\t#CommandLineArgs:",
            "\t#MergeLibraries: True",
            "#End Region",
            "",
        ]
        .map(String::from),
    )
    .collect();
    let mut out = header.join(nl);
    out.push_str(nl);
    out.push_str(code);
    out
}

impl Program {
    /// Writes the test as a project into `dir`: `<stem>.b4j` (`Main.b4j` for
    /// a test in a folder), made by [`project_file`], and each other module
    /// byte for byte beside it. Returns the project file's path.
    pub fn write_project(&self, dir: &Path) -> io::Result<PathBuf> {
        let stem = self
            .path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("test");
        let project = dir.join(format!("{stem}.b4j"));
        let names: Vec<&str> = self.modules.iter().map(|m| m.name.as_str()).collect();
        fs::write(&project, project_file(&self.source(), &names))?;
        for module in &self.modules {
            fs::copy(&module.path, dir.join(format!("{}.bas", module.name)))?;
        }
        Ok(project)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_the_code_unchanged() {
        let code = "Sub Process_Globals\nEnd Sub\n\nSub AppStart (Args() As String)\n    Log(\"a\")\nEnd Sub\n";
        let file = project_file(code, &[]);
        assert!(file.starts_with("AppType=StandardJava\nBuild1=Default,b4j.example\n"));
        assert!(file.contains("\n@EndOfDesignText@\n#Region Project Attributes\n"));
        assert!(file.ends_with(&format!("#End Region\n\n{code}")));
    }

    #[test]
    fn drops_a_module_header_and_keeps_crlf() {
        let file = project_file(
            "Type=StaticCode\r\n@EndOfDesignText@\r\nSub AppStart\r\nEnd Sub\r\n",
            &[],
        );
        assert!(!file.contains("Type=StaticCode"));
        assert!(file.starts_with("AppType=StandardJava\r\n"));
        assert!(file.ends_with("#End Region\r\n\r\nSub AppStart\r\nEnd Sub\r\n"));
        assert_eq!(file.matches("@EndOfDesignText@").count(), 1);
    }

    #[test]
    fn names_the_modules_in_the_header() {
        let file = project_file("Sub AppStart\r\nEnd Sub\r\n", &["Counter", "Module2"]);
        assert!(file.starts_with(
            "AppType=StandardJava\r\nBuild1=Default,b4j.example\r\nGroup=Default Group\r\n\
             Library1=jcore\r\nModule1=Counter\r\nModule2=Module2\r\nNumberOfFiles=0\r\n\
             NumberOfLibraries=1\r\nNumberOfModules=2\r\nVersion=10\r\n@EndOfDesignText@\r\n"
        ));
    }
}
