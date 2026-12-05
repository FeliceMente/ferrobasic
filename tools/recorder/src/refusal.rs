//! What the original toolchain's builder says when it refuses a program: the
//! error and the line it names, read from its output.
//!
//! Two forms are known. The toolchain's own checks print
//!
//! ```text
//! Error parsing program.
//! Error description: Sub process_globals is missing.
//! Error occurred on line: 7 (Main)
//! Log(x)
//! ```
//!
//! and an error of the Java compiler on the generated code prints the line
//! first (recording run 21, `docs/research/recording-run-21.md`):
//!
//! ```text
//! Error: B4J line: 15
//! For Each v In o
//! src\b4j\example\main.java:46: error: incompatible types: ...
//! ```
//!
//! Output in neither form (the builder did not start, a library is missing,
//! ...) is not read as a refusal of the program's code.

/// The first error in the builder's output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// The error: the toolchain's description, or `javac: ` and the Java
    /// compiler's message.
    pub message: String,
    /// The line the builder names, counted as the builder counts: from the
    /// first line after the project file's `@EndOfDesignText@`.
    pub line: Option<usize>,
    /// The code the builder shows for that line, trimmed.
    pub code: Option<String>,
    /// The module the builder names: `Main` in `Error occurred on line: 7
    /// (Main)`; in a Java compiler error, the generated file's stem, which
    /// is the module's name in lower case (`counter` for
    /// `src\b4j\example\counter.java`).
    pub module: Option<String>,
}

/// The refusal in the builder's output `log`, if it has one in a known form.
pub fn parse(log: &str) -> Option<Refusal> {
    let lines: Vec<&str> = log.lines().map(str::trim).collect();
    if let Some(i) = lines.iter().position(|l| l.contains("Error description:")) {
        let message = after(lines[i], "Error description:")?;
        let (line, code, module) = match lines
            .iter()
            .position(|l| l.starts_with("Error occurred on line:"))
        {
            Some(j) => {
                let place = after(lines[j], "Error occurred on line:");
                (
                    number(place.as_deref()),
                    code(lines.get(j + 1)),
                    place.as_deref().and_then(module_in_parentheses),
                )
            }
            None => (None, None, None),
        };
        return Some(Refusal {
            message,
            line,
            code,
            module,
        });
    }
    // A Java compiler error counts only with the line of the program the
    // builder ties it to: without it, it can be the environment's (a
    // missing library on the class path), not the program's.
    let marker = lines.iter().position(|l| l.contains("B4J line:"))?;
    let (file, javac) = lines[marker..]
        .iter()
        .find_map(|l| l.split_once(": error: "))
        .map(|(f, m)| (f, m.trim()))
        .filter(|(_, m)| !m.is_empty())?;
    Some(Refusal {
        message: format!("javac: {javac}"),
        line: number(after(lines[marker], "B4J line:").as_deref()),
        code: code(lines.get(marker + 1)).filter(|c| !c.contains(": error: ")),
        module: java_stem(file),
    })
}

/// `Main` in `7 (Main)`.
fn module_in_parentheses(place: &str) -> Option<String> {
    let inner = place.split_once('(')?.1.split_once(')')?.0.trim();
    (!inner.is_empty()).then(|| inner.to_string())
}

/// `counter` in `src\b4j\example\counter.java:46`.
fn java_stem(file: &str) -> Option<String> {
    let (path, _) = file.rsplit_once(".java:")?;
    let stem = path.rsplit(['\\', '/']).next()?;
    (!stem.is_empty()).then(|| stem.to_string())
}

/// What follows `marker` in `line`, trimmed, if anything does.
fn after(line: &str, marker: &str) -> Option<String> {
    let (_, rest) = line.split_once(marker)?;
    let rest = rest.trim();
    (!rest.is_empty()).then(|| rest.to_string())
}

/// The number `text` starts with: `7` in `7 (Main)`.
fn number(text: Option<&str>) -> Option<usize> {
    let text = text?;
    let digits = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    text[..digits].parse().ok()
}

/// The code line the builder shows after the line number.
fn code(line: Option<&&str>) -> Option<String> {
    let line = line?;
    (!line.is_empty() && !line.starts_with("Word:")).then(|| line.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The builder output of recording run 21, with its Windows line ends.
    const JAVAC: &str = "B4JBuilder v10.70\r\nParsing code.\r\nCompiling generated Java code.\r\n\
        System.Exception: Error: B4J line: 15\r\nFor Each v In o\r\n\
        src\\b4j\\example\\main.java:46: error: incompatible types: Object cannot be converted to IterableList\r\n\
        final anywheresoftware.b4a.BA.IterableList group3 = _o;\r\n1 error\r\n\r\n   in h8.a(a A_0)\r\n\
        Error: B4J line: 15\r\nFor Each v In o\r\n\
        src\\b4j\\example\\main.java:46: error: incompatible types: Object cannot be converted to IterableList\r\n";

    #[test]
    fn reads_a_java_compiler_error() {
        assert_eq!(
            parse(JAVAC),
            Some(Refusal {
                message: "javac: incompatible types: Object cannot be converted to IterableList"
                    .into(),
                line: Some(15),
                code: Some("For Each v In o".into()),
                module: Some("main".into()),
            })
        );
    }

    #[test]
    fn reads_a_toolchain_error() {
        let log = "Parsing code.    (0.00s)\nError parsing program.\n\
            Error description: Undeclared variable 'x' is used before it was assigned any value.\n\
            Error occurred on line: 7 (Main)\nLog(x)\nWord: x\n";
        assert_eq!(
            parse(log),
            Some(Refusal {
                message: "Undeclared variable 'x' is used before it was assigned any value.".into(),
                line: Some(7),
                code: Some("Log(x)".into()),
                module: Some("Main".into()),
            })
        );
        // Without the line, the description alone.
        assert_eq!(
            parse("Error parsing program. Error description: Sub process_globals is missing.\n"),
            Some(Refusal {
                message: "Sub process_globals is missing.".into(),
                line: None,
                code: None,
                module: None,
            })
        );
    }

    #[test]
    fn reads_the_module_named() {
        let log = "Error parsing program.\nError description: Unknown member: x\n\
            Error occurred on line: 3 (Counter)\nLog(x)\n";
        let refusal = parse(log).unwrap();
        assert_eq!(
            (refusal.line, refusal.module.as_deref()),
            (Some(3), Some("Counter"))
        );
        let log = "Error description: x\nError occurred on line: 3\nLog(x)\n";
        assert_eq!(parse(log).unwrap().module, None);
        let javac = JAVAC.replace("main.java", "counter.java");
        assert_eq!(parse(&javac).unwrap().module.as_deref(), Some("counter"));
        let javac = JAVAC.replace("src\\b4j\\example\\main.java:46", "counter.java:46");
        assert_eq!(parse(&javac).unwrap().module.as_deref(), Some("counter"));
    }

    #[test]
    fn ignores_output_without_a_known_error() {
        assert_eq!(parse("Error compiling program.\r\n"), None);
        assert_eq!(parse(""), None);
        assert_eq!(parse("Error description:\n"), None);
        // A Java compiler error the builder ties to no line of the program:
        // here a missing library, the environment's failure.
        assert_eq!(
            parse(
                "Compiling generated Java code.\r\n\
                 src\\b4j\\example\\main.java:3: error: package anywheresoftware.b4a does not exist\r\n\
                 1 error\r\n"
            ),
            None
        );
    }
}
