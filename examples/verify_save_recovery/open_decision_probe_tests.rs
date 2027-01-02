//! OPEN-UI-PROBE-UT-01..14: tests of the real verification example Adapter.
//! These tests deliberately do not depend on the future profile parser.

use super::*;
use std::{
    collections::BTreeMap,
    fmt::Debug,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

const PROFILE: &str = "open_decision_probe.toml";
const C_OK: &str = "[compatibility]\nkind = \"compatible\"\n";
const S_OK: &str = "[consistency]\nkind = \"consistent\"\n";
const C_CONVERTED: &str = "[compatibility]\nkind = \"converted\"\nhandled = false\n";
const C_INCOMPATIBLE: &str = "[compatibility]\nkind = \"incompatible\"\nhandled = false\n";
const S_OPEN: &str = "[consistency]\nkind = \"inconsistent\"\ncan_open = true\ncan_recover = true\nhandled = false\n";
const S_DENIED: &str = "[consistency]\nkind = \"inconsistent\"\ncan_open = false\ncan_recover = true\nhandled = false\n";
const C_REASON: &str = "IT-02: compatibility reason";
const S_REASON: &str = "IT-02: consistency reason";
static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

/// Collect expectation mismatches without stopping other subcases. Fixture
/// setup and observation failures still panic separately from expectation RED.
#[derive(Default)]
struct Checks {
    failures: Vec<String>,
}

impl Checks {
    fn equal<T: Debug + PartialEq>(&mut self, label: &str, actual: &T, expected: &T) {
        if actual != expected {
            self.failures
                .push(format!("{label}: actual={actual:?}, expected={expected:?}"));
        }
    }

    fn require(&mut self, label: &str, condition: bool) {
        if !condition {
            self.failures.push(label.to_owned());
        }
    }
}

/// Emit each subcase by its stable test number and aggregate its result.
struct Suite {
    id: &'static str,
    failed: Vec<String>,
}

impl Suite {
    fn new(id: &'static str) -> Self {
        Self {
            id,
            failed: Vec::new(),
        }
    }

    fn case(&mut self, subcase: &str, run: impl FnOnce(&mut Checks)) {
        let id = format!("{}-{subcase}", self.id);
        let mut checks = Checks::default();
        run(&mut checks);
        if checks.failures.is_empty() {
            println!("{id}: PASS");
        } else {
            let detail = format!("{id}: FAIL\n{}", checks.failures.join("\n"));
            println!("{detail}");
            self.failed.push(detail);
        }
    }

    fn finish(self) {
        assert!(
            self.failed.is_empty(),
            "{}: {} failing subcase(s)\n{}",
            self.id,
            self.failed.len(),
            self.failed.join("\n")
        );
    }
}

/// An exclusive, short-lived synthetic fixture. Never uses the user's
/// persistent verification projects or their evidence directories.
struct Fixture {
    root: PathBuf,
    a: ProjectContext,
    b: ProjectContext,
}

impl Fixture {
    fn new() -> Self {
        let root = loop {
            let sequence = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
            let candidate = std::env::temp_dir().join(format!(
                "workflow-ide-open-probe-{}-{sequence}",
                std::process::id()
            ));
            match fs::create_dir(&candidate) {
                Ok(()) => break candidate,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => panic!("fixture directory: {error}"),
            }
        };
        let a = create_project(&root, "Project-A", "saved-A");
        let b = create_project(&root, "Project-B", "saved-B");
        Self { root, a, b }
    }

    /// Build the actual example Adapter without initializing a window.
    fn adapter(&self) -> ProbeAdapter {
        let state = Rc::new(RefCell::new(ProbeState {
            payload: "saved-A".into(),
            root: Some(self.a.root().to_path_buf()),
            fail_open: false,
            open_attempts: 7,
            open_successes: 5,
            registry_request: Some(RegistryRequest::Inspect),
        }));
        let status = StatusHandle::new();
        for (id, value) in [
            ("payload", "saved-A"),
            ("open", "5/7"),
            ("failure", "OFF"),
            ("registry", "registry-A"),
        ] {
            status
                .register(StatusItem::new(id, id, value))
                .expect("fixture status");
        }
        ProbeAdapter { state, status }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// Create sentinel files in all relevant Project areas; inspection must not
/// alter any of their bytes or create/remove entries.
fn create_project(root: &Path, name: &str, payload: &str) -> ProjectContext {
    let context = ProjectContext::new(root.join(name));
    for directory in [
        context.application_directory(),
        context.framework_directory(),
        context.resource_root(),
    ] {
        fs::create_dir_all(directory).expect("fixture project directory");
    }
    for (path, bytes) in [
        (context.project_file_path(), b"metadata-sentinel".as_slice()),
        (
            context.framework_settings_path(),
            b"framework-sentinel".as_slice(),
        ),
        (
            context.resource_root().join(REGISTERED),
            b"resource-sentinel".as_slice(),
        ),
        (
            context.application_directory().join(PAYLOAD),
            payload.as_bytes(),
        ),
    ] {
        fs::write(path, bytes).expect("fixture project file");
    }
    context
}

fn profile_path(context: &ProjectContext) -> PathBuf {
    context.application_directory().join(PROFILE)
}

fn payload_path(context: &ProjectContext) -> PathBuf {
    context.application_directory().join(PAYLOAD)
}

/// Set only the test-owned sidecar; no production parser is used to generate it.
fn put_profile(context: &ProjectContext, contents: &str) {
    fs::write(profile_path(context), contents).expect("fixture profile");
}

fn profile(case: &str, compatibility: &str, consistency: &str) -> String {
    format!("case = \"{case}\"\n\n{compatibility}\n{consistency}")
}

#[derive(Debug, PartialEq, Eq)]
enum Entry {
    Directory,
    File(Vec<u8>),
}

type Manifest = BTreeMap<PathBuf, Entry>;

/// Compare directory entries and actual file bytes, including absent files.
fn manifest(root: &Path) -> Manifest {
    fn visit(root: &Path, directory: &Path, result: &mut Manifest) {
        for entry in fs::read_dir(directory).expect("fixture directory snapshot") {
            let entry = entry.expect("fixture entry");
            let path = entry.path();
            let relative = path
                .strip_prefix(root)
                .expect("fixture relative path")
                .to_path_buf();
            let kind = entry.file_type().expect("fixture entry type");
            if kind.is_dir() {
                result.insert(relative, Entry::Directory);
                visit(root, &path, result);
            } else if kind.is_file() {
                result.insert(
                    relative,
                    Entry::File(fs::read(path).expect("fixture bytes")),
                );
            } else {
                panic!("unexpected fixture file type: {path:?}");
            }
        }
    }

    let mut result = BTreeMap::new();
    visit(root, root, &mut result);
    result
}

#[derive(Debug, PartialEq, Eq)]
struct Snapshot {
    payload: String,
    root: Option<PathBuf>,
    fail_open: bool,
    open_attempts: u64,
    open_successes: u64,
    registry_request: Option<&'static str>,
    status: Vec<StatusItem>,
}

fn snapshot(adapter: &ProbeAdapter) -> Snapshot {
    let state = adapter.state.borrow();
    Snapshot {
        payload: state.payload.clone(),
        root: state.root.clone(),
        fail_open: state.fail_open,
        open_attempts: state.open_attempts,
        open_successes: state.open_successes,
        registry_request: state.registry_request.map(|request| match request {
            RegistryRequest::Register => "register",
            RegistryRequest::Inspect => "inspect",
        }),
        status: adapter.status.snapshot().expect("fixture status snapshot"),
    }
}

/// Invoke both existing public trait methods, even if one returns an error.
/// Check preservation after each individual call, rather than just the pair.
fn inspect_pair(
    checks: &mut Checks,
    fixture: &Fixture,
    adapter: &mut ProbeAdapter,
    context: &ProjectContext,
) -> (
    io::Result<ProjectDataCompatibility>,
    io::Result<ProjectDataConsistency>,
) {
    let state = snapshot(adapter);
    let files = manifest(&fixture.root);
    let compatibility = adapter.inspect_project_data(context, Some("probe-version"));
    checks.equal("inspect: state", &snapshot(adapter), &state);
    checks.equal("inspect: files", &manifest(&fixture.root), &files);
    let consistency = adapter.check_project_consistency(context);
    checks.equal("check: state", &snapshot(adapter), &state);
    checks.equal("check: files", &manifest(&fixture.root), &files);
    (compatibility, consistency)
}

fn assert_value<T: Debug + PartialEq>(
    checks: &mut Checks,
    label: &str,
    actual: io::Result<T>,
    expected: T,
) {
    match actual {
        Ok(value) => checks.equal(label, &value, &expected),
        Err(error) => checks
            .failures
            .push(format!("{label}: unexpected error {error:?}")),
    }
}

fn assert_valid(
    checks: &mut Checks,
    fixture: &Fixture,
    adapter: &mut ProbeAdapter,
    context: &ProjectContext,
    compatibility: ProjectDataCompatibility,
    consistency: ProjectDataConsistency,
) {
    let (c, s) = inspect_pair(checks, fixture, adapter, context);
    assert_value(checks, "compatibility", c, compatibility);
    assert_value(checks, "consistency", s, consistency);
}

fn assert_error<T: Debug>(
    checks: &mut Checks,
    label: &str,
    actual: io::Result<T>,
    kind: io::ErrorKind,
    profile_details: Option<(&ProjectContext, &str)>,
) {
    match actual {
        Err(error) => {
            checks.equal(label, &error.kind(), &kind);
            if let Some((context, cause)) = profile_details {
                let message = error.to_string();
                let path = profile_path(context);
                let root = context.root();
                let path_debug = format!("{path:?}");
                let root_debug = format!("{root:?}");
                checks.require(
                    &format!("{label}: no candidate path in {message:?}"),
                    message.contains(path.to_string_lossy().as_ref())
                        || message.contains(root.to_string_lossy().as_ref())
                        || message.contains(path_debug.as_str())
                        || message.contains(root_debug.as_str()),
                );
                // Exclude the path itself: e.g. the .toml extension is not
                // evidence that a TOML parse error was actually reported.
                let reason_text = message
                    .replace(path_debug.as_str(), "")
                    .replace(root_debug.as_str(), "")
                    .replace(path.to_string_lossy().as_ref(), "")
                    .replace(root.to_string_lossy().as_ref(), "");
                let cause = cause.to_lowercase();
                checks.require(
                    &format!("{label}: missing cause {cause:?} in {message:?}"),
                    reason_text.to_lowercase().contains(cause.as_str()),
                );
            }
        }
        Ok(value) => checks
            .failures
            .push(format!("{label}: expected {kind:?}, got {value:?}")),
    }
}

fn assert_profile_error(checks: &mut Checks, fixture: &Fixture, kind: io::ErrorKind, cause: &str) {
    let mut adapter = fixture.adapter();
    let (c, s) = inspect_pair(checks, fixture, &mut adapter, &fixture.b);
    let details = Some((&fixture.b, cause));
    assert_error(checks, "inspect error", c, kind, details);
    assert_error(checks, "check error", s, kind, details);
}

/// Keep literal TOML inputs and decoded expected reasons independent.
struct Reason {
    id: &'static str,
    line: &'static str,
    expected: Option<&'static str>,
}
const REASONS: [Reason; 3] = [
    Reason {
        id: "absent",
        line: "",
        expected: None,
    },
    Reason {
        id: "empty",
        line: "reason = \"\"\n",
        expected: Some(""),
    },
    Reason {
        id: "text",
        line: "reason = \"  日本語・🧪\\n行2\\t終端  \"\n",
        expected: Some("  日本語・🧪\n行2\t終端  "),
    },
];

#[test]
fn open_ui_probe_ut_01_missing_profile() {
    let mut suite = Suite::new("OPEN-UI-PROBE-UT-01");
    suite.case("legacy", |checks| {
        let fixture = Fixture::new();
        let mut adapter = fixture.adapter();
        assert_valid(
            checks,
            &fixture,
            &mut adapter,
            &fixture.a,
            ProjectDataCompatibility::Compatible,
            ProjectDataConsistency::Consistent,
        );
    });
    suite.finish();
}

#[test]
fn open_ui_probe_ut_02_explicit_normal() {
    let mut suite = Suite::new("OPEN-UI-PROBE-UT-02");
    suite.case("normal", |checks| {
        let fixture = Fixture::new();
        put_profile(&fixture.b, &profile("UT-02", C_OK, S_OK));
        let mut adapter = fixture.adapter();
        assert_valid(
            checks,
            &fixture,
            &mut adapter,
            &fixture.b,
            ProjectDataCompatibility::Compatible,
            ProjectDataConsistency::Consistent,
        );
    });
    suite.finish();
}

/// UT-03/04: each compatibility variant with all reason/handled combinations.
fn compatibility_cases(suite: &mut Suite, converted: bool) {
    let kind = if converted {
        "converted"
    } else {
        "incompatible"
    };
    for reason in &REASONS {
        for handled in [false, true] {
            let id = format!("{}-handled-{handled}", reason.id);
            suite.case(&id, |checks| {
                let fixture = Fixture::new();
                let table = format!(
                    "[compatibility]\nkind = \"{kind}\"\nhandled = {handled}\n{}",
                    reason.line
                );
                put_profile(&fixture.b, &profile(&id, &table, S_OK));
                let value = reason.expected.map(str::to_owned);
                let expected = if converted {
                    ProjectDataCompatibility::Converted {
                        reason: value,
                        handled,
                    }
                } else {
                    ProjectDataCompatibility::Incompatible {
                        reason: value,
                        handled,
                    }
                };
                let mut adapter = fixture.adapter();
                assert_valid(
                    checks,
                    &fixture,
                    &mut adapter,
                    &fixture.b,
                    expected,
                    ProjectDataConsistency::Consistent,
                );
            });
        }
    }
}

#[test]
fn open_ui_probe_ut_03_converted() {
    let mut suite = Suite::new("OPEN-UI-PROBE-UT-03");
    compatibility_cases(&mut suite, true);
    suite.finish();
}

#[test]
fn open_ui_probe_ut_04_incompatible() {
    let mut suite = Suite::new("OPEN-UI-PROBE-UT-04");
    compatibility_cases(&mut suite, false);
    suite.finish();
}

#[test]
fn open_ui_probe_ut_05_inconsistent() {
    let mut suite = Suite::new("OPEN-UI-PROBE-UT-05");
    for reason in &REASONS {
        for can_open in [false, true] {
            for can_recover in [false, true] {
                for handled in [false, true] {
                    let id = format!(
                        "{}-open-{can_open}-recover-{can_recover}-handled-{handled}",
                        reason.id
                    );
                    suite.case(&id, |checks| {
                        let fixture = Fixture::new();
                        let table = format!(
                            "[consistency]\nkind = \"inconsistent\"\ncan_open = {can_open}\ncan_recover = {can_recover}\nhandled = {handled}\n{}",
                            reason.line
                        );
                        put_profile(&fixture.b, &profile(&id, C_OK, &table));
                        let mut adapter = fixture.adapter();
                        assert_valid(
                            checks,
                            &fixture,
                            &mut adapter,
                            &fixture.b,
                            ProjectDataCompatibility::Compatible,
                            ProjectDataConsistency::Inconsistent {
                                reason: reason.expected.map(str::to_owned),
                                can_open,
                                can_recover,
                                handled,
                            },
                        );
                    });
                }
            }
        }
    }
    suite.finish();
}

/// Independent expected values for all manual IT-02 numbered profiles.
fn it02_compatibility(kind: &str, with_reason: bool) -> ProjectDataCompatibility {
    let reason = with_reason.then(|| C_REASON.to_owned());
    match kind {
        "converted" => ProjectDataCompatibility::Converted {
            reason,
            handled: false,
        },
        "incompatible" => ProjectDataCompatibility::Incompatible {
            reason,
            handled: false,
        },
        "compatible" => ProjectDataCompatibility::Compatible,
        _ => panic!("unknown test compatibility: {kind}"),
    }
}

fn it02_consistency(kind: &str, with_reason: bool) -> ProjectDataConsistency {
    match kind {
        "consistent" => ProjectDataConsistency::Consistent,
        "open" | "denied" => ProjectDataConsistency::Inconsistent {
            reason: with_reason.then(|| S_REASON.to_owned()),
            can_open: kind == "open",
            can_recover: true,
            handled: false,
        },
        _ => panic!("unknown test consistency: {kind}"),
    }
}

#[test]
fn open_ui_probe_ut_06_it02_profiles() {
    let mut suite = Suite::new("OPEN-UI-PROBE-UT-06");
    for (number, c_kind, c_table, c_reason, s_kind, s_table, s_reason) in [
        (1, "converted", C_CONVERTED, true, "consistent", S_OK, false),
        (
            2,
            "converted",
            C_CONVERTED,
            false,
            "consistent",
            S_OK,
            false,
        ),
        (
            3,
            "incompatible",
            C_INCOMPATIBLE,
            true,
            "consistent",
            S_OK,
            false,
        ),
        (
            4,
            "incompatible",
            C_INCOMPATIBLE,
            false,
            "consistent",
            S_OK,
            false,
        ),
        (5, "compatible", C_OK, false, "open", S_OPEN, true),
        (6, "compatible", C_OK, false, "open", S_OPEN, false),
        (7, "compatible", C_OK, false, "denied", S_DENIED, true),
        (8, "compatible", C_OK, false, "denied", S_DENIED, false),
        (
            9,
            "incompatible",
            C_INCOMPATIBLE,
            true,
            "denied",
            S_DENIED,
            true,
        ),
        (
            10,
            "incompatible",
            C_INCOMPATIBLE,
            true,
            "denied",
            S_DENIED,
            false,
        ),
        (
            11,
            "incompatible",
            C_INCOMPATIBLE,
            false,
            "denied",
            S_DENIED,
            true,
        ),
        (
            12,
            "incompatible",
            C_INCOMPATIBLE,
            false,
            "denied",
            S_DENIED,
            false,
        ),
    ] {
        let id = format!("IT-02-{number:02}");
        suite.case(&id, |checks| {
            let fixture = Fixture::new();
            let mut c_text = c_table.to_owned();
            let mut s_text = s_table.to_owned();
            if c_reason {
                c_text.push_str(&format!("reason = \"{C_REASON}\"\n"));
            }
            if s_reason {
                s_text.push_str(&format!("reason = \"{S_REASON}\"\n"));
            }
            put_profile(
                &fixture.b,
                &profile(&format!("OPEN-UI-{id}"), &c_text, &s_text),
            );
            let mut adapter = fixture.adapter();
            assert_valid(
                checks,
                &fixture,
                &mut adapter,
                &fixture.b,
                it02_compatibility(c_kind, c_reason),
                it02_consistency(s_kind, s_reason),
            );
        });
    }
    suite.finish();
}

/// Exercise a complete invalid profile through both existing trait methods.
fn invalid_profile(suite: &mut Suite, id: &str, text: &str, cause: &str) {
    suite.case(id, |checks| {
        let fixture = Fixture::new();
        put_profile(&fixture.b, text);
        assert_profile_error(checks, &fixture, io::ErrorKind::InvalidData, cause);
    });
}

#[test]
fn open_ui_probe_ut_07_required_profile_fields() {
    let mut suite = Suite::new("OPEN-UI-PROBE-UT-07");
    for (id, top, c_table, s_table, cause) in [
        ("case-missing", "", C_OK, S_OK, "case"),
        ("case-empty", "case = \"\"\n", C_OK, S_OK, "case"),
        ("case-whitespace", "case = \" \\t \"\n", C_OK, S_OK, "case"),
        ("case-type", "case = 9\n", C_OK, S_OK, "case"),
        (
            "compatibility-missing",
            "case = \"x\"\n",
            "",
            S_OK,
            "compatibility",
        ),
        (
            "consistency-missing",
            "case = \"x\"\n",
            C_OK,
            "",
            "consistency",
        ),
        (
            "unknown-top",
            "case = \"x\"\nextra_top = true\n",
            C_OK,
            S_OK,
            "extra_top",
        ),
        (
            "duplicate-case",
            "case = \"x\"\ncase = \"y\"\n",
            C_OK,
            S_OK,
            "case",
        ),
    ] {
        invalid_profile(
            &mut suite,
            id,
            &format!("{top}\n{c_table}\n{s_table}"),
            cause,
        );
    }
    suite.finish();
}

#[test]
fn open_ui_probe_ut_08_strict_schema() {
    let mut suite = Suite::new("OPEN-UI-PROBE-UT-08");
    for (axis, normal, other) in [("compatibility", C_OK, S_OK), ("consistency", S_OK, C_OK)] {
        let mut invalid_axis = |id: &str, table: &str, cause: &str| {
            let name = format!("{axis}-{id}");
            let text = if axis == "compatibility" {
                profile(&name, table, other)
            } else {
                profile(&name, other, table)
            };
            invalid_profile(&mut suite, &name, &text, cause);
        };
        invalid_axis(
            "unknown-kind",
            &format!("[{axis}]\nkind = \"unknown_kind\"\n"),
            "unknown_kind",
        );
        invalid_axis("kind-missing", &format!("[{axis}]\n"), "kind");
        invalid_axis("kind-type", &format!("[{axis}]\nkind = 1\n"), "kind");
        invalid_axis(
            "unknown-attribute",
            &format!("{normal}extra_axis = true\n"),
            "extra_axis",
        );
        invalid_axis(
            "duplicate-kind",
            &format!("{normal}kind = \"duplicate\"\n"),
            "kind",
        );
        for (attribute, value) in [
            ("reason", "\"not allowed\""),
            ("handled", "true"),
            ("can_open", "true"),
            ("can_recover", "false"),
        ] {
            invalid_axis(
                &format!("normal-extra-{attribute}"),
                &format!("{normal}{attribute} = {value}\n"),
                attribute,
            );
        }
    }

    for (kind, normal) in [("converted", C_CONVERTED), ("incompatible", C_INCOMPATIBLE)] {
        for (id, table, cause) in [
            (
                "handled-missing",
                normal.replace("handled = false\n", ""),
                "handled",
            ),
            (
                "handled-type",
                normal.replace("handled = false", "handled = \"false\""),
                "handled",
            ),
            ("reason-type", format!("{normal}reason = 1\n"), "reason"),
            (
                "unknown-attribute",
                format!("{normal}extra_variant = true\n"),
                "extra_variant",
            ),
            (
                "extra-can-open",
                format!("{normal}can_open = true\n"),
                "can_open",
            ),
            (
                "extra-can-recover",
                format!("{normal}can_recover = true\n"),
                "can_recover",
            ),
            (
                "duplicate-handled",
                format!("{normal}handled = true\n"),
                "handled",
            ),
            (
                "duplicate-reason",
                format!("{normal}reason = \"a\"\nreason = \"b\"\n"),
                "reason",
            ),
        ] {
            let name = format!("{kind}-{id}");
            invalid_profile(&mut suite, &name, &profile(&name, &table, S_OK), cause);
        }
    }

    for (attribute, value) in [
        ("can_open", "false"),
        ("can_recover", "true"),
        ("handled", "false"),
    ] {
        let original = format!("{attribute} = {value}");
        let missing = S_DENIED.replace(&format!("{original}\n"), "");
        let wrong_type = S_DENIED.replace(&original, &format!("{attribute} = \"{value}\""));
        let duplicate = format!("{S_DENIED}{attribute} = {value}\n");
        for (id, table) in [
            ("missing", missing),
            ("type", wrong_type),
            ("duplicate", duplicate),
        ] {
            let name = format!("inconsistent-{attribute}-{id}");
            invalid_profile(&mut suite, &name, &profile(&name, C_OK, &table), attribute);
        }
    }
    for (id, additional, cause) in [
        ("reason-type", "reason = 1\n", "reason"),
        (
            "unknown-attribute",
            "extra_variant = true\n",
            "extra_variant",
        ),
        (
            "duplicate-reason",
            "reason = \"a\"\nreason = \"b\"\n",
            "reason",
        ),
    ] {
        let name = format!("inconsistent-{id}");
        invalid_profile(
            &mut suite,
            &name,
            &profile(&name, C_OK, &format!("{S_DENIED}{additional}")),
            cause,
        );
    }
    suite.finish();
}

#[test]
fn open_ui_probe_ut_09_profile_read_errors() {
    let mut suite = Suite::new("OPEN-UI-PROBE-UT-09");
    invalid_profile(&mut suite, "malformed-toml", "[compatibility", "toml");
    suite.case("invalid-utf8", |checks| {
        let fixture = Fixture::new();
        let path = profile_path(&fixture.b);
        fs::write(&path, [0xff, 0xfe]).expect("invalid UTF-8 fixture");
        let expected = fs::read_to_string(&path).expect_err("invalid UTF-8 fixture");
        assert_eq!(expected.kind(), io::ErrorKind::InvalidData);
        assert_profile_error(checks, &fixture, expected.kind(), "UTF-8");
    });
    suite.case("directory", |checks| {
        let fixture = Fixture::new();
        let path = profile_path(&fixture.b);
        fs::create_dir(&path).expect("directory profile fixture");
        let expected = fs::read_to_string(&path).expect_err("directory read fixture");
        assert_ne!(expected.kind(), io::ErrorKind::NotFound);
        assert_profile_error(checks, &fixture, expected.kind(), &expected.to_string());
    });
    suite.finish();
}

#[test]
fn open_ui_probe_ut_10_payload_errors() {
    let mut suite = Suite::new("OPEN-UI-PROBE-UT-10");
    for use_profile in [false, true] {
        for invalid in [
            "missing",
            "empty",
            "whitespace",
            "invalid-utf8",
            "directory",
        ] {
            suite.case(&format!("profile-{use_profile}-{invalid}"), |checks| {
                let fixture = Fixture::new();
                if use_profile {
                    put_profile(&fixture.b, &profile("UT-10", C_OK, S_OK));
                }
                let path = payload_path(&fixture.b);
                match invalid {
                    "missing" => fs::remove_file(&path).expect("remove test payload"),
                    "empty" => fs::write(&path, b"").expect("empty test payload"),
                    "whitespace" => fs::write(&path, b" \r\n\t").expect("whitespace payload"),
                    "invalid-utf8" => fs::write(&path, [0xff]).expect("invalid UTF-8 payload"),
                    "directory" => {
                        fs::remove_file(&path).expect("remove test payload");
                        fs::create_dir(&path).expect("payload directory");
                    }
                    _ => unreachable!(),
                }
                let expected_kind = match invalid {
                    "empty" | "whitespace" => io::ErrorKind::InvalidData,
                    _ => fs::read_to_string(&path)
                        .expect_err("invalid payload fixture")
                        .kind(),
                };
                let mut adapter = fixture.adapter();
                let (c, s) = inspect_pair(checks, &fixture, &mut adapter, &fixture.b);
                assert_error(checks, "inspect payload", c, expected_kind, None);
                assert_error(checks, "check payload", s, expected_kind, None);
            });
        }
    }
    suite.finish();
}

#[test]
fn open_ui_probe_ut_11_candidate_isolation() {
    let mut suite = Suite::new("OPEN-UI-PROBE-UT-11");
    suite.case("switch-roots", |checks| {
        let fixture = Fixture::new();
        let b2 = create_project(&fixture.root, "Project-B2", "saved-B2");
        put_profile(&fixture.b, &profile("B1", C_CONVERTED, S_OK));
        put_profile(&b2, &profile("B2", C_OK, S_DENIED));
        let mut adapter = fixture.adapter();
        for (context, c, s) in [
            (
                &fixture.a,
                ProjectDataCompatibility::Compatible,
                ProjectDataConsistency::Consistent,
            ),
            (
                &fixture.b,
                it02_compatibility("converted", false),
                ProjectDataConsistency::Consistent,
            ),
            (
                &b2,
                ProjectDataCompatibility::Compatible,
                it02_consistency("denied", false),
            ),
            (
                &fixture.a,
                ProjectDataCompatibility::Compatible,
                ProjectDataConsistency::Consistent,
            ),
        ] {
            assert_valid(checks, &fixture, &mut adapter, context, c, s);
        }
    });
    suite.case("replace-between-inspections", |checks| {
        let fixture = Fixture::new();
        let mut adapter = fixture.adapter();
        put_profile(&fixture.b, &profile("first", C_CONVERTED, S_OK));
        let before_state = snapshot(&adapter);
        let before_files = manifest(&fixture.root);
        let first = adapter.inspect_project_data(&fixture.b, None);
        assert_value(
            checks,
            "first compatibility",
            first,
            it02_compatibility("converted", false),
        );
        checks.equal("first state", &snapshot(&adapter), &before_state);
        checks.equal("first files", &manifest(&fixture.root), &before_files);

        // Deliberately change the candidate between inspect and check. This
        // detects a profile cached by inspect and wrongly reused by check.
        put_profile(&fixture.b, &profile("second", C_INCOMPATIBLE, S_DENIED));
        let changed_files = manifest(&fixture.root);
        let second = adapter.check_project_consistency(&fixture.b);
        assert_value(
            checks,
            "second consistency",
            second,
            it02_consistency("denied", false),
        );
        checks.equal("second state", &snapshot(&adapter), &before_state);
        checks.equal("second files", &manifest(&fixture.root), &changed_files);
        assert_valid(
            checks,
            &fixture,
            &mut adapter,
            &fixture.b,
            it02_compatibility("incompatible", false),
            it02_consistency("denied", false),
        );
        fs::remove_file(profile_path(&fixture.b)).expect("remove test profile");
        assert_valid(
            checks,
            &fixture,
            &mut adapter,
            &fixture.b,
            ProjectDataCompatibility::Compatible,
            ProjectDataConsistency::Consistent,
        );
    });
    suite.finish();
}

#[test]
fn open_ui_probe_ut_12_inspection_preservation() {
    let mut suite = Suite::new("OPEN-UI-PROBE-UT-12");
    for (id, contents) in [
        ("missing", None),
        ("normal", Some(profile("normal", C_OK, S_OK))),
        (
            "combined",
            Some(profile("combined", C_INCOMPATIBLE, S_DENIED)),
        ),
        ("invalid", Some("invalid [".into())),
    ] {
        suite.case(id, |checks| {
            let fixture = Fixture::new();
            if let Some(contents) = contents {
                put_profile(&fixture.b, &contents);
            }
            let mut adapter = fixture.adapter();
            // Pre-existing failure injection and a queued registry request
            // must remain untouched during both inspection methods.
            {
                let mut state = adapter.state.borrow_mut();
                state.fail_open = true;
                state.registry_request = Some(RegistryRequest::Register);
                show_state(&state, &adapter.status);
            }
            let (c, s) = inspect_pair(checks, &fixture, &mut adapter, &fixture.b);
            match id {
                "combined" => {
                    assert_value(
                        checks,
                        "compatibility",
                        c,
                        it02_compatibility("incompatible", false),
                    );
                    assert_value(checks, "consistency", s, it02_consistency("denied", false));
                }
                "invalid" => {
                    let details = Some((&fixture.b, "toml"));
                    assert_error(
                        checks,
                        "inspect error",
                        c,
                        io::ErrorKind::InvalidData,
                        details,
                    );
                    assert_error(
                        checks,
                        "check error",
                        s,
                        io::ErrorKind::InvalidData,
                        details,
                    );
                }
                _ => {
                    assert_value(
                        checks,
                        "compatibility",
                        c,
                        ProjectDataCompatibility::Compatible,
                    );
                    assert_value(checks, "consistency", s, ProjectDataConsistency::Consistent);
                }
            }
        });
    }
    suite.finish();
}

/// Project activation updates only payload, counters and their three status
/// fields. Construct the expected snapshot independently from show_state.
fn expected_activation(mut before: Snapshot, success: bool) -> Snapshot {
    before.open_attempts += 1;
    if success {
        before.open_successes += 1;
        before.payload = "saved-B".into();
    }
    for status in &mut before.status {
        match status.id.as_str() {
            "payload" => status.value = before.payload.clone(),
            "open" => {
                status.value = format!("{}/{}", before.open_successes, before.open_attempts);
            }
            "failure" => status.value = if before.fail_open { "ON" } else { "OFF" }.into(),
            _ => {}
        }
    }
    before
}

#[test]
fn open_ui_probe_ut_13_activation_regression() {
    let mut suite = Suite::new("OPEN-UI-PROBE-UT-13");
    for use_profile in [false, true] {
        for mode in ["success", "fail-open", "payload-read-fail"] {
            suite.case(&format!("profile-{use_profile}-{mode}"), |checks| {
                let fixture = Fixture::new();
                if use_profile {
                    put_profile(&fixture.b, &profile("UT-13", C_CONVERTED, S_OK));
                }
                let mut adapter = fixture.adapter();
                if mode == "fail-open" {
                    let mut state = adapter.state.borrow_mut();
                    state.fail_open = true;
                    show_state(&state, &adapter.status);
                } else if mode == "payload-read-fail" {
                    fs::remove_file(payload_path(&fixture.b)).expect("remove test payload");
                }
                let before = snapshot(&adapter);
                let files = manifest(&fixture.root);
                let result = adapter.open_project_data(&fixture.b, &fixture.b, None);
                match mode {
                    "success" => assert_value(checks, "activation", result, ()),
                    "fail-open" => {
                        assert_error(checks, "activation", result, io::ErrorKind::Other, None)
                    }
                    _ => assert_error(checks, "activation", result, io::ErrorKind::NotFound, None),
                }
                checks.equal(
                    "activation state",
                    &snapshot(&adapter),
                    &expected_activation(before, mode == "success"),
                );
                checks.equal("activation files", &manifest(&fixture.root), &files);
            });
        }
    }
    suite.finish();
}

#[test]
fn open_ui_probe_ut_14_save_regression() {
    let mut suite = Suite::new("OPEN-UI-PROBE-UT-14");
    for use_profile in [false, true] {
        for save_as in [false, true] {
            suite.case(
                &format!("profile-{use_profile}-save-as-{save_as}"),
                |checks| {
                    let fixture = Fixture::new();
                    if use_profile {
                        put_profile(&fixture.a, &profile("source", C_OK, S_OK));
                        put_profile(&fixture.b, &profile("destination", C_CONVERTED, S_OK));
                    }
                    let mut adapter = fixture.adapter();
                    let before = snapshot(&adapter);
                    let mut expected = manifest(&fixture.root);
                    let relative = payload_path(&fixture.b)
                        .strip_prefix(&fixture.root)
                        .expect("test destination")
                        .to_path_buf();
                    expected.insert(relative, Entry::File(before.payload.as_bytes().to_vec()));
                    let result = if save_as {
                        adapter.save_project_data_as(Some(&fixture.a), &fixture.b, "test-save")
                    } else {
                        adapter.save_project_data(&fixture.b, "test-save")
                    };
                    match result {
                        Ok(value) => checks.equal("data_version", &value.data_version, &None),
                        Err(error) => checks
                            .failures
                            .push(format!("unexpected save error: {error:?}")),
                    }
                    checks.equal("save state", &snapshot(&adapter), &before);
                    checks.equal("save files", &manifest(&fixture.root), &expected);
                },
            );
        }
    }
    suite.finish();
}
