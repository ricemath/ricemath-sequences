//! Language gap lists shrink independently and merge without conflicts.
mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const HEAD: &str =
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n";

struct Tree(PathBuf);

impl Tree {
    fn new(tag: &str) -> Option<Self> {
        let source =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_language_functions.py");
        if !source.is_file() {
            assert!(!Path::new(env!("CARGO_MANIFEST_DIR")).join(".git").exists());
            return None;
        }
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let tree = Self(std::env::temp_dir().join(format!(
            "language_parity_{tag}_{}_{unique}",
            std::process::id()
        )));
        tree.put(
            "tools/check_language_functions.py",
            &fs::read_to_string(source).unwrap(),
        );
        tree.put("capi/include/sequences.h", "void rm_sequences_alpha(void);\nvoid rm_sequences_beta(void);\nvoid rm_sequences_gamma(void);\n");
        tree.put("go/api.go", "package sequences\n");
        tree.put("java/Api.java", "class Api {}\n");
        Some(tree)
    }

    fn put(&self, name: &str, text: &str) {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn text(&self, name: &str) -> String {
        fs::read_to_string(self.0.join(name)).unwrap()
    }

    fn run(&self, args: &[&str]) -> (bool, String) {
        let output = Command::new("python3")
            .args(["-I", "tools/check_language_functions.py"])
            .args(args)
            .current_dir(&self.0)
            .output()
            .unwrap();
        (
            output.status.success(),
            String::from_utf8_lossy(&[output.stdout, output.stderr].concat()).into_owned(),
        )
    }

    fn good(&self, args: &[&str]) {
        let (ok, text) = self.run(args);
        assert!(ok, "{args:?}: {text}");
    }

    fn git(&self, args: &[&str]) {
        let output = Command::new("git")
            .args([
                "-c",
                "core.hooksPath=/dev/null",
                "-c",
                "commit.gpgSign=false",
            ])
            .args(args)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_AUTHOR_NAME", "Test")
            .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
            .env("GIT_COMMITTER_NAME", "Test")
            .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
            .current_dir(&self.0)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn creates_sorted_files_for_each_language() {
    common::replay("fibonacci", |case| {
        ricemath_sequences::fibonacci::<u128>(case.arg(0))
    });
    let Some(tree) = Tree::new("create") else {
        return;
    };
    tree.good(&["--write"]);
    let expected = format!("{HEAD}alpha\nbeta\ngamma\n");
    assert_eq!(tree.text("tools/language_gaps/go.txt"), expected);
    assert_eq!(tree.text("tools/language_gaps/java.txt"), expected);
    assert!(!tree.0.join("tools/language_gaps.txt").exists());
    assert_eq!(
        fs::read_dir(tree.0.join("tools/language_gaps"))
            .unwrap()
            .count(),
        2
    );
    tree.good(&[]);
    tree.put("go/api.go", "package sequences\nfunc Alpha() {}\n");
    tree.put("java/Api.java", "class Api { void alpha() {} }\n");
    tree.good(&["--self-test"]);
}

#[test]
fn removes_only_proven_gaps_and_preserves_other_bytes() {
    let Some(tree) = Tree::new("shrink") else {
        return;
    };
    tree.good(&["--write"]);
    let other = tree.text("tools/language_gaps/java.txt");
    let other_time = fs::metadata(tree.0.join("tools/language_gaps/java.txt"))
        .unwrap()
        .modified()
        .unwrap();
    tree.put("go/api.go", "package sequences\nfunc Alpha() {}\n");
    let (ok, text) = tree.run(&[]);
    assert!(
        !ok && text.contains("go: alpha is there: run --write"),
        "{text}"
    );
    tree.good(&["--write"]);
    assert_eq!(
        tree.text("tools/language_gaps/go.txt"),
        format!("{HEAD}beta\ngamma\n")
    );
    assert_eq!(tree.text("tools/language_gaps/java.txt"), other);
    assert_eq!(
        fs::metadata(tree.0.join("tools/language_gaps/java.txt"))
            .unwrap()
            .modified()
            .unwrap(),
        other_time
    );
    tree.put(
        "go/api.go",
        "package sequences\nfunc Alpha() {}\nfunc Beta() {}\nfunc Gamma() {}\n",
    );
    tree.good(&["--write"]);
    assert!(!tree.0.join("tools/language_gaps/go.txt").exists());
    assert_eq!(tree.text("tools/language_gaps/java.txt"), other);
    tree.good(&["--write"]);
    assert!(!tree.0.join("tools/language_gaps/go.txt").exists());
}

#[test]
fn never_restores_removed_lines_or_missing_language_files() {
    let Some(tree) = Tree::new("no_add") else {
        return;
    };
    tree.good(&["--write"]);
    tree.put(
        "tools/language_gaps/go.txt",
        &format!("{HEAD}beta\ngamma\n"),
    );
    let (ok, text) = tree.run(&["--write"]);
    assert!(!ok && text.contains("go: alpha is absent"), "{text}");
    assert_eq!(
        tree.text("tools/language_gaps/go.txt"),
        format!("{HEAD}beta\ngamma\n")
    );
    fs::remove_file(tree.0.join("tools/language_gaps/java.txt")).unwrap();
    let (ok, text) = tree.run(&["--write"]);
    assert!(!ok && text.contains("java: alpha is absent"), "{text}");
    assert!(!tree.0.join("tools/language_gaps/java.txt").exists());
}

#[test]
fn refuses_wrong_filenames_and_legacy_file_without_mutation() {
    let Some(tree) = Tree::new("wrong") else {
        return;
    };
    tree.good(&["--write"]);
    let before = tree.text("tools/language_gaps/go.txt");
    for name in ["unknown.txt", "go.csv", "go"] {
        tree.put(&format!("tools/language_gaps/{name}"), "alpha\n");
        for mode in [vec![], vec!["--write"]] {
            let (ok, text) = tree.run(&mode);
            assert!(!ok && text.contains(name), "{text}");
            assert_eq!(tree.text("tools/language_gaps/go.txt"), before);
        }
        fs::remove_file(tree.0.join("tools/language_gaps").join(name)).unwrap();
    }
    tree.put("tools/language_gaps.txt", "alpha: go java\n");
    for mode in [vec![], vec!["--write"]] {
        let (ok, text) = tree.run(&mode);
        assert!(
            !ok && text.contains("git rm tools/language_gaps.txt")
                && text.contains("python3 -I tools/check_language_functions.py --write"),
            "{text}"
        );
        assert_eq!(tree.text("tools/language_gaps/go.txt"), before);
    }
}

#[test]
fn keeps_absence_exception_and_stale_gap_checks_strict() {
    let Some(tree) = Tree::new("strict") else {
        return;
    };
    tree.good(&["--write"]);
    tree.put("docs/language-coverage.md", "| go | alpha | later |\n");
    let (ok, text) = tree.run(&[]);
    assert!(!ok && text.contains("this is no reason: later"), "{text}");
    tree.put(
        "docs/language-coverage.md",
        "| go | absent_* | incompatible type |\n",
    );
    let (ok, text) = tree.run(&[]);
    assert!(
        !ok && text.contains("the exception is not necessary"),
        "{text}"
    );
    tree.put(
        "docs/language-coverage.md",
        "| go | alpha | incompatible type |\n",
    );
    let (ok, text) = tree.run(&[]);
    assert!(
        !ok && text.contains("go: alpha is there: run --write"),
        "{text}"
    );
    tree.good(&["--write"]);
    assert_eq!(
        tree.text("tools/language_gaps/go.txt"),
        format!("{HEAD}beta\ngamma\n")
    );
}

#[test]
fn different_languages_finishing_same_function_merge_cleanly() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let Some(tree) = Tree::new("merge") else {
        return;
    };
    tree.good(&["--write"]);
    tree.git(&["init", "-q"]);
    tree.git(&["add", "."]);
    tree.git(&["commit", "-q", "-m", "initial"]);
    tree.git(&["checkout", "-q", "-b", "first"]);
    tree.put("go/api.go", "package sequences\nfunc Alpha() {}\n");
    tree.good(&["--write"]);
    tree.git(&["add", "."]);
    tree.git(&["commit", "-q", "-m", "complete first language"]);
    tree.git(&["checkout", "-q", "-b", "second", "HEAD~1"]);
    tree.put("java/Api.java", "class Api { void alpha() {} }\n");
    tree.good(&["--write"]);
    tree.git(&["add", "."]);
    tree.git(&["commit", "-q", "-m", "complete second language"]);
    tree.git(&["merge", "--no-edit", "first"]);
    tree.good(&[]);
    for language in ["go", "java"] {
        assert_eq!(
            tree.text(&format!("tools/language_gaps/{language}.txt")),
            format!("{HEAD}beta\ngamma\n")
        );
    }
}
