//! The tasks of this repository. Each CI step runs one of them.

use crate::{SELF_CHECK, Step, Task};

use std::path::Path;

use smop::prelude::*;

/// Checks the syntax of `assets/init.js` as an ES module.
fn init_syntax(root: &Path) -> Result<()> {
    let source = fs::read_string(root.join("assets/init.js"))?;
    sh::cmd("node")
        .args(["--input-type=module", "--check"])
        .stdin(source)
        .dir(root)
        .echo()
        .run()?;
    Ok(())
}

/// The tasks, in the order of `cargo xtask list`.
pub const TASKS: &[Task] = &[
    Task {
        name: "fmt",
        about: "Check the format of each crate.",
        steps: &[Step::Cargo(&["fmt", "--all", "--", "--check"])],
    },
    Task {
        name: "clippy",
        about: "Lint each target with default features, then with all features, warnings denied.",
        steps: &[
            Step::Cargo(&[
                "clippy",
                "--locked",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ]),
            Step::Cargo(&[
                "clippy",
                "--locked",
                "--all-targets",
                "--all-features",
                "--",
                "-D",
                "warnings",
            ]),
        ],
    },
    Task {
        name: "self-check",
        about: "Lint and test the xtask crate: the task table and the CI guards.",
        steps: SELF_CHECK,
    },
    Task {
        name: "test",
        about: "Run the tests with default features, then the library and doc tests with each locale and hyphenation, then with arbitrary-precision JSON.",
        steps: &[
            Step::Cargo(&["test", "--locked"]),
            Step::Cargo(&[
                "test",
                "--locked",
                "--lib",
                "--features",
                "all-locales,hyphenation",
            ]),
            Step::Cargo(&[
                "test",
                "--locked",
                "--doc",
                "--features",
                "all-locales,hyphenation",
            ]),
            Step::Cargo(&[
                "test",
                "--locked",
                "--lib",
                "--features",
                "serde_json/arbitrary_precision",
            ]),
        ],
    },
    Task {
        name: "doc",
        about: "Build the API docs with warnings denied.",
        steps: &[Step::CargoEnv(
            &[("RUSTDOCFLAGS", "-D warnings")],
            &["doc", "--locked", "--no-deps", "--all-features"],
        )],
    },
    Task {
        name: "system",
        about: "Run the Chromium system tests, without and with each locale.",
        steps: &[
            Step::Cargo(&[
                "test",
                "--locked",
                "--features",
                "system-tests",
                "--test",
                "system",
            ]),
            Step::Cargo(&[
                "test",
                "--locked",
                "--features",
                "system-tests,all-locales",
                "--test",
                "system",
            ]),
        ],
    },
    Task {
        name: "coverage",
        about: "Run the library tests with coverage. Fail under 90% of the lines.",
        steps: &[Step::Cargo(&[
            "llvm-cov",
            "--locked",
            "--lib",
            "--features",
            "all-locales,hyphenation",
            "--fail-under-lines",
            "90",
        ])],
    },
    Task {
        name: "vendor-check",
        about: "Check the init.js syntax, rebuild the Univer bundle from the npm lockfile, and fail when it differs from the committed one.",
        steps: &[
            Step::Run("init-syntax", init_syntax),
            Step::CmdIn("vendor", "npm", &["ci", "--ignore-scripts"]),
            Step::CmdIn("vendor", "npm", &["run", "build"]),
            Step::Cmd(
                "git",
                &["diff", "--exit-code", "--", "assets", "src/bundle_files.rs"],
            ),
        ],
    },
    Task {
        name: "msrv",
        about: "Check the library on the MSRV toolchain (1.97.0).",
        steps: &[Step::Toolchain("1.97.0", &["check", "--locked", "--lib"])],
    },
    Task {
        name: "package",
        about: "Package the crate.",
        steps: &[Step::Cargo(&["package", "--locked"])],
    },
    Task {
        name: "pre-commit",
        about: "Run fmt, clippy and test. The git hook runs this task.",
        steps: &[Step::Task("fmt"), Step::Task("clippy"), Step::Task("test")],
    },
];

/// The tasks of `cargo xtask ci`, in the order of the CI jobs.
pub const CI: &[&str] = &[
    "fmt",
    "clippy",
    "self-check",
    "test",
    "doc",
    "system",
    "coverage",
    "vendor-check",
    "msrv",
    "package",
];

/// The tasks that only run locally. CI does not run them.
pub const LOCAL: &[&str] = &["pre-commit"];
