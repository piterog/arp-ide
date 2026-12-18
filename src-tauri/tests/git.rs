#![cfg(target_os = "linux")]

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

use uuid::Uuid;

struct DemoGit {
    root: PathBuf,
    repo: PathBuf,
    remote: PathBuf,
}

impl DemoGit {
    fn new() -> Self {
        Self::with_format("sha1")
    }

    fn with_format(format: &str) -> Self {
        let root = std::env::temp_dir().join(format!("arp-git-{}", Uuid::new_v4()));
        fs::create_dir_all(root.join("repo/src")).expect("create temporary repo");
        fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/git/project/src/message.txt"),
            root.join("repo/src/message.txt"),
        )
        .expect("copy Git fixture");
        let demo = Self {
            repo: root.join("repo"),
            remote: root.join("remote.git"),
            root,
        };
        demo.git_at(
            &demo.root,
            [
                "init",
                "--bare",
                "--object-format",
                format,
                "--initial-branch=main",
                "remote.git",
            ],
        );
        demo.ok(["init", "--object-format", format, "--initial-branch=main"]);
        demo.git(["config", "user.name", "ArP Demo"]);
        demo.git(["config", "user.email", "arp-demo@example.invalid"]);
        demo.git(["add", "src/message.txt"]);
        demo.git(["commit", "-m", "fixture inicial"]);
        demo.git(["remote", "add", "origin", demo.remote.to_str().unwrap()]);
        demo.git(["push", "--set-upstream", "origin", "main"]);
        demo
    }

    fn git<const N: usize>(&self, args: [&str; N]) -> Output {
        self.git_at(&self.repo, args)
    }

    fn git_at<const N: usize>(&self, cwd: &Path, args: [&str; N]) -> Output {
        Command::new("git")
            .args(["-C", cwd.to_str().expect("UTF-8 temp path")])
            .args(args)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_TERMINAL_PROMPT", "0")
            .output()
            .expect("run local Git command")
    }

    fn ok<const N: usize>(&self, args: [&str; N]) -> String {
        let output = self.git(args);
        assert!(
            output.status.success(),
            "git command failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    fn clone(&self, name: &str) -> PathBuf {
        let path = self.root.join(name);
        let output = Command::new("git")
            .args([
                "clone",
                self.remote.to_str().unwrap(),
                path.to_str().unwrap(),
            ])
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_TERMINAL_PROMPT", "0")
            .output()
            .expect("clone the local bare remote");
        assert!(output.status.success());
        self.git_at(&path, ["config", "user.name", "ArP Demo"]);
        self.git_at(&path, ["config", "user.email", "arp-demo@example.invalid"]);
        path
    }

    fn make_content_conflict(&self, path: &str, incoming: &[u8], local: &[u8]) {
        self.ok(["switch", "-c", "incoming"]);
        fs::write(self.repo.join(path), incoming).expect("write incoming conflict version");
        self.ok(["add", "--", path]);
        self.ok(["commit", "-m", "incoming conflict version"]);
        self.ok(["switch", "main"]);
        fs::write(self.repo.join(path), local).expect("write local conflict version");
        self.ok(["add", "--", path]);
        self.ok(["commit", "-m", "local conflict version"]);
        assert!(!self.git(["merge", "incoming"]).status.success());
    }

    fn make_delete_modify_conflict(&self) {
        self.ok(["switch", "-c", "incoming"]);
        fs::write(
            self.repo.join("src/message.txt"),
            "incoming modified version\n",
        )
        .unwrap();
        self.ok(["add", "--", "src/message.txt"]);
        self.ok(["commit", "-m", "incoming modify"]);
        self.ok(["switch", "main"]);
        self.ok(["rm", "--", "src/message.txt"]);
        self.ok(["commit", "-m", "local delete"]);
        assert!(!self.git(["merge", "incoming"]).status.success());
    }

    fn make_rename_modify_conflict(&self) {
        self.ok(["switch", "-c", "incoming"]);
        self.ok(["mv", "--", "src/message.txt", "src/renamed-message.txt"]);
        fs::write(
            self.repo.join("src/renamed-message.txt"),
            "incoming line\nstable context\n",
        )
        .unwrap();
        self.ok(["add", "--", "src/renamed-message.txt"]);
        self.ok(["commit", "-m", "incoming rename"]);
        self.ok(["switch", "main"]);
        fs::write(
            self.repo.join("src/message.txt"),
            "local line\nstable context\n",
        )
        .unwrap();
        self.ok(["add", "--", "src/message.txt"]);
        self.ok(["commit", "-m", "local modify"]);
        assert!(!self.git(["merge", "incoming"]).status.success());
    }
}

impl Drop for DemoGit {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.root) {
            eprintln!("could not remove temporary Git fixture: {error}");
        }
    }
}

#[test]
fn status_diff_stage_unstage_and_commit_report_expected_local_state() {
    let demo = DemoGit::new();
    fs::write(
        demo.repo.join("src/message.txt"),
        "changed line\nstable context\n",
    )
    .unwrap();
    fs::write(demo.repo.join("untracked.txt"), "untracked\n").unwrap();

    let status = demo.ok(["status", "--porcelain=v1"]);
    assert!(status.contains(" M src/message.txt"));
    assert!(status.contains("?? untracked.txt"));
    assert!(
        demo.ok(["diff", "--", "src/message.txt"])
            .contains("-original line")
    );

    demo.ok(["add", "--", "src/message.txt"]);
    assert!(
        demo.ok(["diff", "--cached", "--", "src/message.txt"])
            .contains("+changed line")
    );
    demo.ok(["reset", "--", "src/message.txt"]);
    assert!(
        demo.ok(["status", "--porcelain=v1"])
            .contains(" M src/message.txt")
    );

    demo.ok(["add", "--", "src/message.txt"]);
    demo.ok(["commit", "-m", "update message"]);
    let status = demo.ok(["status", "--porcelain=v1"]);
    assert!(
        !status.contains("src/message.txt"),
        "tracked file should be clean: {status:?}"
    );
    assert!(
        status.contains("?? untracked.txt"),
        "untracked file stays visible: {status:?}"
    );
    assert!(
        demo.ok(["log", "-1", "--format=%s"])
            .contains("update message")
    );
}

#[test]
fn pull_and_push_synchronize_only_the_local_bare_remote() {
    let demo = DemoGit::new();
    let peer = demo.clone("peer");
    fs::write(peer.join("src/message.txt"), "peer line\nstable context\n").unwrap();
    let peer_commit = demo.git_at(&peer, ["commit", "-am", "peer update"]);
    assert!(peer_commit.status.success());
    let push = demo.git_at(&peer, ["push", "origin", "main"]);
    assert!(push.status.success());

    demo.ok(["pull", "--ff-only", "origin", "main"]);
    assert_eq!(
        fs::read_to_string(demo.repo.join("src/message.txt")).unwrap(),
        "peer line\nstable context\n"
    );

    fs::write(
        demo.repo.join("src/message.txt"),
        "local line\nstable context\n",
    )
    .unwrap();
    demo.ok(["commit", "-am", "local update"]);
    demo.ok(["push", "origin", "main"]);
    assert!(
        demo.git_at(&peer, ["pull", "--ff-only", "origin", "main"])
            .status
            .success()
    );
    assert_eq!(
        fs::read_to_string(peer.join("src/message.txt")).unwrap(),
        "local line\nstable context\n"
    );
}

#[test]
fn conflict_and_failed_push_preserve_local_commit_as_partial_success() {
    let demo = DemoGit::new();
    let peer = demo.clone("peer");

    fs::write(
        demo.repo.join("src/message.txt"),
        "local conflict\nstable context\n",
    )
    .unwrap();
    demo.ok(["commit", "-am", "local conflict side"]);
    fs::write(
        peer.join("src/message.txt"),
        "peer conflict\nstable context\n",
    )
    .unwrap();
    assert!(
        demo.git_at(&peer, ["commit", "-am", "peer conflict side"])
            .status
            .success()
    );
    assert!(
        demo.git_at(&peer, ["push", "origin", "main"])
            .status
            .success()
    );

    let push = demo.git(["push", "origin", "main"]);
    assert!(
        !push.status.success(),
        "non-fast-forward push must be visible as failure"
    );
    let local_commit = demo.ok(["log", "-1", "--format=%s"]);
    assert!(local_commit.contains("local conflict side"));

    let pull = demo.git(["pull", "--no-rebase", "origin", "main"]);
    assert!(
        !pull.status.success(),
        "divergent edits must report a merge conflict"
    );
    let status = demo.ok(["status", "--porcelain=v1"]);
    assert!(
        status.contains("src/message.txt"),
        "conflicted file should be reported: {status:?}"
    );
    let conflict = fs::read_to_string(demo.repo.join("src/message.txt")).unwrap();
    assert!(conflict.contains("<<<<<<< HEAD"));
    assert!(conflict.contains("local conflict"));
    assert!(conflict.contains("peer conflict"));
    assert!(
        demo.ok(["log", "-1", "--format=%s"])
            .contains("local conflict side")
    );
}

use arp_poc::{
    core::workspace::{WorkspaceRegistry, WorkspaceTarget, WorkspaceTrust},
    services::git::{
        BranchMutationKind, ConflictSide, GitComparisonScope, GitErrorCode, GitRequest,
        GitResponse, GitService,
    },
};
use std::sync::atomic::{AtomicBool, Ordering};

fn trusted(demo: &DemoGit) -> (WorkspaceRegistry, arp_poc::core::workspace::Workspace) {
    trusted_path(&demo.repo)
}

fn trusted_path(repo: &Path) -> (WorkspaceRegistry, arp_poc::core::workspace::Workspace) {
    let registry = WorkspaceRegistry::new().unwrap();
    let workspace = registry
        .open(
            "main",
            repo.to_path_buf(),
            WorkspaceTarget {
                php_target: "7.0".into(),
                laravel_major: None,
            },
        )
        .unwrap();
    registry
        .set_trust("main", workspace.id(), WorkspaceTrust::Trusted)
        .unwrap();
    (registry, workspace)
}

#[test]
fn history_paginates_merges_and_binds_single_use_cursors_to_head_and_workspace() {
    let demo = DemoGit::new();
    demo.ok(["switch", "-c", "side"]);
    demo.ok(["commit", "--allow-empty", "-m", "side commit"]);
    let side = demo.ok(["rev-parse", "HEAD"]).trim().to_owned();
    demo.ok(["switch", "main"]);
    for n in 0..51 {
        demo.ok(["commit", "--allow-empty", "-m", &format!("main {n}")]);
    }
    demo.ok(["merge", "--no-ff", "-m", "fixture merge", "side"]);
    demo.ok(["switch", "-c", "unrelated"]);
    demo.ok(["commit", "--allow-empty", "-m", "unrelated commit"]);
    let unrelated = demo.ok(["rev-parse", "HEAD"]).trim().to_owned();
    demo.ok(["switch", "--detach", "main"]);
    let index = fs::read(demo.repo.join(".git/index")).unwrap();
    let head = fs::read(demo.repo.join(".git/HEAD")).unwrap();
    let expected_order = demo.ok(["rev-list", "--topo-order", "HEAD"]);
    let (registry, workspace) = trusted(&demo);
    let other = registry
        .open(
            "other",
            demo.repo.clone(),
            WorkspaceTarget {
                php_target: "7.0".into(),
                laravel_major: None,
            },
        )
        .unwrap();
    registry
        .set_trust("other", other.id(), WorkspaceTrust::Trusted)
        .unwrap();
    let service = GitService::new(None).unwrap();
    let cancel = AtomicBool::new(false);
    let execute = |request| service.execute(&registry, "main", workspace.id(), request, &cancel);
    let first_page = || {
        let GitResponse::History {
            commits,
            next_cursor: Some(cursor),
            head_oid,
            limit_reached,
        } = execute(GitRequest::History { cursor: None }).unwrap()
        else {
            panic!("expected first page and cursor");
        };
        assert_eq!(head_oid.as_deref(), expected_order.lines().next());
        assert_eq!(commits.len(), 50);
        assert_eq!(commits[0].subject, "fixture merge");
        assert_eq!(commits[0].author, "ArP Demo");
        assert_eq!(commits[0].parents.len(), 2);
        assert!(commits[0].parents.contains(&side));
        assert!(!limit_reached);
        (commits, cursor)
    };
    let (first, cursor) = first_page();
    let next = || GitRequest::History {
        cursor: Some(cursor.clone()),
    };
    let bad_token = format!(
        "{}{}",
        if cursor.starts_with('0') { "1" } else { "0" },
        &cursor[1..]
    );
    assert_eq!(
        execute(GitRequest::History {
            cursor: Some(bad_token)
        })
        .unwrap_err()
        .code,
        GitErrorCode::HistoryStale
    );
    assert_eq!(
        service
            .execute(&registry, "other", other.id(), next(), &cancel)
            .unwrap_err()
            .code,
        GitErrorCode::HistoryStale
    );
    let GitResponse::History {
        commits: rest,
        next_cursor: None,
        ..
    } = execute(next()).unwrap()
    else {
        panic!("expected last page");
    };
    assert_eq!(
        first
            .iter()
            .chain(&rest)
            .map(|commit| commit.oid.as_str())
            .collect::<Vec<_>>(),
        expected_order.lines().collect::<Vec<_>>()
    );
    assert!(
        !first
            .iter()
            .chain(&rest)
            .any(|commit| commit.oid == unrelated)
    );
    assert_eq!(
        execute(next()).unwrap_err().code,
        GitErrorCode::HistoryStale
    );
    assert_eq!(fs::read(demo.repo.join(".git/index")).unwrap(), index);
    assert_eq!(fs::read(demo.repo.join(".git/HEAD")).unwrap(), head);

    let (_, cursor) = first_page();
    for _ in 0..2 {
        assert!(matches!(
            execute(GitRequest::HistoryDismiss {
                cursor: cursor.clone()
            })
            .unwrap(),
            GitResponse::Completed
        ));
    }
    assert_eq!(
        execute(GitRequest::History {
            cursor: Some(cursor)
        })
        .unwrap_err()
        .code,
        GitErrorCode::HistoryStale
    );
    let (_, cursor) = first_page();
    registry
        .set_trust("main", workspace.id(), WorkspaceTrust::Untrusted)
        .unwrap();
    let request = || GitRequest::History {
        cursor: Some(cursor.clone()),
    };
    assert_eq!(
        execute(request()).unwrap_err().code,
        GitErrorCode::Untrusted
    );
    service.forget_workspace(workspace.id()).unwrap();
    registry
        .set_trust("main", workspace.id(), WorkspaceTrust::Trusted)
        .unwrap();
    assert_eq!(
        execute(request()).unwrap_err().code,
        GitErrorCode::HistoryStale
    );

    let (_, cursor) = first_page();
    demo.ok(["update-ref", "--no-deref", "HEAD", &side]);
    let stale = execute(GitRequest::History {
        cursor: Some(cursor),
    })
    .unwrap_err();
    assert_eq!(stale.code, GitErrorCode::HistoryStale, "{stale}");
}

#[test]
fn history_rejects_arbitrary_revisions_and_cancels_before_copy() {
    for field in ["head", "ref", "oid", "args", "offset"] {
        let mut request = serde_json::json!({ "type": "history", "cursor": null });
        request[field] = serde_json::json!("HEAD");
        assert!(serde_json::from_value::<GitRequest>(request).is_err());
    }
    let demo = DemoGit::new();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::default();
    assert_eq!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::History { cursor: None },
                &AtomicBool::new(true),
            )
            .unwrap_err()
            .code,
        GitErrorCode::Cancelled
    );
}

#[test]
fn history_paginates_packed_sha256_commits() {
    let demo = DemoGit::with_format("sha256");
    for n in 1..54 {
        demo.ok(["commit", "--allow-empty", "-m", &format!("SHA-256 {n}")]);
    }
    demo.ok(["gc"]);
    let expected = demo.ok(["rev-list", "--topo-order", "HEAD"]);
    let expected: Vec<_> = expected.lines().collect();
    assert_eq!(expected.len(), 54);
    let packs = fs::read_dir(demo.repo.join(".git/objects/pack")).unwrap();
    let indexes: Vec<_> = packs
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "idx"))
        .collect();
    let packed = indexes
        .iter()
        .map(|index| demo.ok(["verify-pack", "-v", index.to_str().unwrap()]))
        .collect::<Vec<_>>();
    for oid in &expected {
        assert_eq!(oid.len(), 64);
        assert!(packed.iter().any(|index| {
            index
                .lines()
                .any(|line| line.starts_with(&format!("{oid} commit ")))
        }));
        let loose = demo
            .repo
            .join(".git/objects")
            .join(&oid[..2])
            .join(&oid[2..]);
        assert!(!loose.exists(), "fixture commit also exists loose: {oid}");
    }

    let (registry, workspace) = trusted(&demo);
    let service = GitService::default();
    let page = |cursor| {
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::History { cursor },
                &AtomicBool::new(false),
            )
            .unwrap()
    };
    let GitResponse::History {
        head_oid: Some(first_head),
        commits: first,
        next_cursor: Some(cursor),
        limit_reached: false,
    } = page(None)
    else {
        panic!("expected first SHA-256 page")
    };
    let GitResponse::History {
        head_oid: Some(second_head),
        commits: last,
        next_cursor: None,
        limit_reached: false,
    } = page(Some(cursor))
    else {
        panic!("expected last SHA-256 page")
    };
    assert_eq!(first_head, expected[0]);
    assert_eq!(second_head, first_head);
    assert_eq!((first.len(), last.len()), (50, 4));
    for (index, commit) in first.iter().chain(&last).enumerate() {
        assert_eq!(commit.oid, expected[index]);
        assert_eq!(
            commit
                .parents
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            expected
                .get(index + 1)
                .map_or_else(Vec::new, |oid| vec![*oid]),
        );
    }
}

#[test]
#[ignore = "reports elapsed time without a performance threshold"]
fn history_measure_first_page() {
    fn source_bytes(directory: &Path) -> u64 {
        fs::read_dir(directory)
            .unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                let meta = fs::symlink_metadata(entry.path()).unwrap();
                if meta.is_dir() {
                    source_bytes(&entry.path())
                } else {
                    assert!(meta.is_file(), "unexpected non-regular entry in fixture");
                    meta.len()
                }
            })
            .sum()
    }

    let demo = DemoGit::new();
    demo.ok(["config", "maintenance.auto", "false"]);
    let (registry, workspace) = trusted(&demo);
    let service = GitService::default();
    for total in [1, 54] {
        if total > 1 {
            for n in 1..total {
                demo.ok(["commit", "--allow-empty", "-m", &format!("measurement {n}")]);
            }
        }
        let git_bytes = source_bytes(&demo.repo.join(".git"));
        let started = std::time::Instant::now();
        let result = service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::History { cursor: None },
                &AtomicBool::new(false),
            )
            .unwrap();
        let elapsed = started.elapsed();
        let GitResponse::History {
            commits,
            next_cursor,
            ..
        } = result
        else {
            panic!("expected history page");
        };
        assert_eq!(commits.len(), total.min(50));
        assert_eq!(next_cursor.is_some(), total > 50);
        println!(
            "history source_git_bytes={git_bytes} total_commits={total} returned_commits={} elapsed_ms={:.3} rss_pss=not_measured",
            commits.len(),
            elapsed.as_secs_f64() * 1_000.0,
        );
    }
}

#[test]
fn history_represents_unborn_head_and_shallow_boundary() {
    let demo = DemoGit::new();
    demo.ok(["commit", "--allow-empty", "-m", "tip"]);
    let oid = demo.ok(["rev-parse", "HEAD"]).trim().to_owned();
    let parent = demo.ok(["rev-parse", "HEAD^"]).trim().to_owned();
    let init = demo.git_at(
        &demo.root,
        [
            "init",
            "--object-format=sha256",
            "--initial-branch=main",
            "empty",
        ],
    );
    assert!(init.status.success());
    let shallow = demo.root.join("shallow");
    let clone = demo.git_at(
        &demo.root,
        [
            "clone",
            "--depth=1",
            &format!("file://{}", demo.repo.display()),
            "shallow",
        ],
    );
    assert!(
        clone.status.success(),
        "{}",
        String::from_utf8_lossy(&clone.stderr)
    );

    let read = |repo: &Path| {
        let (registry, workspace) = trusted_path(repo);
        GitService::new(None)
            .unwrap()
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::History { cursor: None },
                &AtomicBool::new(false),
            )
            .unwrap()
    };
    let empty = demo.root.join("empty");
    assert!(matches!(read(&empty),
        GitResponse::History { head_oid: None, commits, next_cursor: None, limit_reached: false }
        if commits.is_empty()
    ));
    for args in [
        vec!["config", "user.name", "ArP Demo"],
        vec!["config", "user.email", "arp-demo@example.invalid"],
        vec!["commit", "--allow-empty", "-m", "SHA-256 commit"],
        vec!["gc"],
    ] {
        let output = Command::new("git")
            .current_dir(&empty)
            .args(args)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    assert!(matches!(read(&empty),
        GitResponse::History { head_oid: Some(head), commits, next_cursor: None, limit_reached: false }
        if head.len() == 64 && commits.len() == 1 && commits[0].subject == "SHA-256 commit"
    ));
    assert!(matches!(read(&shallow),
        GitResponse::History { head_oid: Some(head), commits, next_cursor: None, limit_reached: false }
        if head == oid && commits.len() == 1 && commits[0].shallow_boundary && commits[0].parents == [parent]
    ));
}

#[test]
fn file_comparison_reads_head_index_and_disk_without_mutation() {
    let demo = DemoGit::new();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::new(None).unwrap();
    let cancel = AtomicBool::new(false);
    let path = "src/message.txt";
    let original = fs::read_to_string(demo.repo.join(path)).unwrap();
    let head_oid = demo
        .ok(["rev-parse", "HEAD:src/message.txt"])
        .trim()
        .to_owned();
    fs::write(demo.repo.join(path), "staged\n").unwrap();
    demo.ok(["add", "--", path]);
    let index_after_stage = fs::read(demo.repo.join(".git/index")).unwrap();
    let staged_oid = demo.ok(["rev-parse", ":src/message.txt"]).trim().to_owned();
    fs::write(demo.repo.join(path), "worktree\n").unwrap();
    let run = |scope| {
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::FileComparison {
                    path: path.into(),
                    scope,
                },
                &cancel,
            )
            .unwrap()
    };
    let GitResponse::FileComparison { left, right, .. } = run(GitComparisonScope::Staged) else {
        panic!("wrong response")
    };
    assert_eq!(left.text.as_deref(), Some(original.as_str()));
    assert_eq!(left.revision.as_deref(), Some(head_oid.as_str()));
    assert_eq!(right.text.as_deref(), Some("staged\n"));
    assert_eq!(right.revision.as_deref(), Some(staged_oid.as_str()));
    let GitResponse::FileComparison { left, right, .. } = run(GitComparisonScope::Unstaged) else {
        panic!("wrong response")
    };
    assert_eq!(left.text.as_deref(), Some("staged\n"));
    assert_eq!(left.revision.as_deref(), Some(staged_oid.as_str()));
    assert_eq!(right.text.as_deref(), Some("worktree\n"));
    assert_eq!(demo.ok(["show", ":src/message.txt"]), "staged\n");
    assert_eq!(
        fs::read(demo.repo.join(".git/index")).unwrap(),
        index_after_stage
    );
    assert_eq!(
        fs::read_to_string(demo.repo.join(path)).unwrap(),
        "worktree\n"
    );
}

#[test]
fn file_comparison_preserves_sha256_revisions_and_exact_disk_bytes() {
    use sha2::{Digest, Sha256};

    let demo = DemoGit::with_format("sha256");
    let (registry, workspace) = trusted(&demo);
    let service = GitService::new(None).unwrap();
    let cancel = AtomicBool::new(false);
    let path = "src/message.txt";
    let head_blob = demo
        .ok(["rev-parse", "HEAD:src/message.txt"])
        .trim()
        .to_owned();
    let head_text = fs::read_to_string(demo.repo.join(path)).unwrap();
    let staged_bytes = b"\xEF\xBB\xBFstaged\r\n";
    let worktree_bytes = b"\xEF\xBB\xBFworktree\r\n";
    fs::write(demo.repo.join(path), staged_bytes).unwrap();
    demo.ok(["add", "--", path]);
    let staged_oid = demo.ok(["rev-parse", ":src/message.txt"]).trim().to_owned();
    let index_after_stage = fs::read(demo.repo.join(".git/index")).unwrap();
    fs::write(demo.repo.join(path), worktree_bytes).unwrap();

    let run = |scope| {
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::FileComparison {
                    path: path.into(),
                    scope,
                },
                &cancel,
            )
            .unwrap()
    };
    let GitResponse::FileComparison { left, right, .. } = run(GitComparisonScope::Staged) else {
        panic!("wrong staged response")
    };
    assert_eq!(left.text.as_deref(), Some(head_text.as_str()));
    assert_eq!(left.revision.as_deref(), Some(head_blob.as_str()));
    assert_eq!(right.text.as_deref(), Some("\u{feff}staged\r\n"));
    assert_eq!(right.revision.as_deref(), Some(staged_oid.as_str()));

    let GitResponse::FileComparison { left, right, .. } = run(GitComparisonScope::Unstaged) else {
        panic!("wrong unstaged response")
    };
    assert_eq!(left.text.as_deref(), Some("\u{feff}staged\r\n"));
    assert_eq!(left.revision.as_deref(), Some(staged_oid.as_str()));
    assert_eq!(right.text.as_deref(), Some("\u{feff}worktree\r\n"));
    let disk_digest = format!(
        ":{}",
        Sha256::digest(worktree_bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    );
    let disk_revision = right.revision.expect("present disk side has a revision");
    assert!(disk_revision.ends_with(&disk_digest));
    assert_eq!(
        fs::read(demo.repo.join(".git/index")).unwrap(),
        index_after_stage
    );
    assert_eq!(fs::read(demo.repo.join(path)).unwrap(), worktree_bytes);
}

#[test]
fn file_comparison_distinguishes_staged_creation_deletion_and_unborn_head() {
    let demo = DemoGit::new();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::new(None).unwrap();
    let cancel = AtomicBool::new(false);
    let run = |path: &str| {
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::FileComparison {
                    path: path.into(),
                    scope: GitComparisonScope::Staged,
                },
                &cancel,
            )
            .unwrap()
    };

    fs::write(demo.repo.join("src/created.txt"), b"created\n").unwrap();
    demo.ok(["add", "--", "src/created.txt"]);
    let GitResponse::FileComparison { left, right, .. } = run("src/created.txt") else {
        panic!("staged creation response")
    };
    assert_eq!(left.state, "absent");
    assert_eq!(right.text.as_deref(), Some("created\n"));
    assert_eq!(right.revision.as_ref().map(String::len), Some(40));

    let original = fs::read(demo.repo.join("src/message.txt")).unwrap();
    demo.ok(["rm", "--", "src/message.txt"]);
    let GitResponse::FileComparison { left, right, .. } = run("src/message.txt") else {
        panic!("staged deletion response")
    };
    assert_eq!(
        left.text.as_deref(),
        Some(std::str::from_utf8(&original).unwrap())
    );
    assert_eq!(right.state, "absent");

    demo.ok(["update-ref", "-d", "refs/heads/main"]);
    let GitResponse::FileComparison { left, right, .. } = run("src/created.txt") else {
        panic!("unborn HEAD response")
    };
    assert_eq!(left.state, "absent");
    assert_eq!(right.text.as_deref(), Some("created\n"));
}

#[test]
fn file_comparison_rejects_unresolved_conflicts_in_both_scopes() {
    let demo = DemoGit::new();
    let peer = demo.clone("comparison-conflict-peer");
    let (registry, workspace) = trusted(&demo);
    let service = GitService::new(Some(demo.remote.clone())).unwrap();
    let cancel = AtomicBool::new(false);
    fs::write(demo.repo.join("src/message.txt"), "local conflict\n").unwrap();
    demo.ok(["commit", "-am", "local conflict"]);
    fs::write(peer.join("src/message.txt"), "peer conflict\n").unwrap();
    assert!(
        demo.git_at(&peer, ["commit", "-am", "peer conflict"])
            .status
            .success()
    );
    assert!(
        demo.git_at(&peer, ["push", "origin", "main"])
            .status
            .success()
    );
    assert!(
        !demo
            .git(["pull", "--no-rebase", "origin", "main"])
            .status
            .success()
    );

    for scope in [GitComparisonScope::Staged, GitComparisonScope::Unstaged] {
        let error = service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::FileComparison {
                    path: "src/message.txt".into(),
                    scope,
                },
                &cancel,
            )
            .unwrap_err();
        assert_eq!(error.code, GitErrorCode::InvalidInput);
        assert!(!error.may_have_changed);
    }
}

#[test]
fn file_comparison_handles_absence_and_rejects_binary_and_unsafe_paths() {
    let demo = DemoGit::new();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::new(None).unwrap();
    let cancel = AtomicBool::new(false);
    let run = |path: &str| {
        service.execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::FileComparison {
                path: path.into(),
                scope: GitComparisonScope::Unstaged,
            },
            &cancel,
        )
    };
    fs::write(demo.repo.join("src/new.txt"), "new\n").unwrap();
    let GitResponse::FileComparison { left, right, .. } = run("src/new.txt").unwrap() else {
        panic!("wrong response")
    };
    assert_eq!(left.state, "absent");
    assert_eq!(right.text.as_deref(), Some("new\n"));

    fs::write(demo.repo.join("empty.txt"), b"").unwrap();
    let GitResponse::FileComparison { left, right, .. } = run("empty.txt").unwrap() else {
        panic!("empty file response")
    };
    assert_eq!(left.state, "absent");
    assert_eq!(right.state, "present");
    assert_eq!(right.text.as_deref(), Some(""));

    fs::write(demo.repo.join("-leading-option.txt"), b"literal path\n").unwrap();
    let GitResponse::FileComparison { right, .. } = run("-leading-option.txt").unwrap() else {
        panic!("leading option path response")
    };
    assert_eq!(right.text.as_deref(), Some("literal path\n"));

    fs::write(demo.repo.join("src/new.txt"), [0xff, 0xfe]).unwrap();
    assert_eq!(
        run("src/new.txt").unwrap_err().code,
        GitErrorCode::InvalidInput
    );
    fs::write(demo.repo.join("src/new.txt"), b"\0binary").unwrap();
    assert_eq!(
        run("src/new.txt").unwrap_err().code,
        GitErrorCode::InvalidInput
    );
    assert_eq!(
        run("../outside").unwrap_err().code,
        GitErrorCode::InvalidInput
    );
    assert!(!run("../outside").unwrap_err().may_have_changed);
    assert_eq!(
        run(":src/message.txt").unwrap_err().code,
        GitErrorCode::InvalidInput
    );

    let sentinel = demo.root.join("external-sentinel");
    fs::write(&sentinel, b"EXTERNAL_SECRET_SENTINEL").unwrap();
    std::os::unix::fs::symlink(&sentinel, demo.repo.join("external-link.txt")).unwrap();
    let error = run("external-link.txt").unwrap_err();
    assert_eq!(error.code, GitErrorCode::InvalidInput);
    assert!(!error.message.contains("EXTERNAL_SECRET_SENTINEL"));
}

#[test]
fn file_comparison_rejects_intent_to_add_and_alternate_object_stores() {
    let demo = DemoGit::new();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::new(None).unwrap();
    let cancel = AtomicBool::new(false);
    fs::write(demo.repo.join("src/intent.txt"), "content\n").unwrap();
    demo.ok(["add", "-N", "--", "src/intent.txt"]);
    let run = |path: &str, scope| {
        service.execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::FileComparison {
                path: path.into(),
                scope,
            },
            &cancel,
        )
    };
    for scope in [GitComparisonScope::Staged, GitComparisonScope::Unstaged] {
        assert_eq!(
            run("src/intent.txt", scope).unwrap_err().code,
            GitErrorCode::InvalidInput
        );
    }
    assert!(matches!(
        run("src/message.txt", GitComparisonScope::Staged).unwrap(),
        GitResponse::FileComparison { .. }
    ));
    fs::write(
        demo.repo.join(".git/objects/info/alternates"),
        "/tmp/other-objects\n",
    )
    .unwrap();
    assert_eq!(
        run("src/message.txt", GitComparisonScope::Staged)
            .unwrap_err()
            .code,
        GitErrorCode::InvalidInput
    );
}

#[test]
fn file_comparison_preserves_unusual_names_and_rejects_json_limit() {
    let demo = DemoGit::new();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::new(None).unwrap();
    let cancel = AtomicBool::new(false);
    let path = "src/ name:\nç.txt ";
    fs::write(demo.repo.join(path), "text\r\n").unwrap();
    let run = || {
        service.execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::FileComparison {
                path: path.into(),
                scope: GitComparisonScope::Unstaged,
            },
            &cancel,
        )
    };
    let GitResponse::FileComparison { right, .. } = run().unwrap() else {
        panic!("wrong response")
    };
    assert_eq!(right.text.as_deref(), Some("text\r\n"));
    fs::write(demo.repo.join(path), "\"".repeat(600_000)).unwrap();
    assert_eq!(run().unwrap_err().code, GitErrorCode::LimitExceeded);
}

#[test]
fn file_comparison_rejects_external_object_symlink() {
    let demo = DemoGit::new();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::new(None).unwrap();
    let cancel = AtomicBool::new(false);
    let sentinel = demo.repo.parent().unwrap().join("outside-sentinel");
    fs::write(&sentinel, "SECRET_SENTINEL").unwrap();
    std::os::unix::fs::symlink(&sentinel, demo.repo.join(".git/objects/unsafe-link")).unwrap();
    for scope in [GitComparisonScope::Staged, GitComparisonScope::Unstaged] {
        let error = service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::FileComparison {
                    path: "src/message.txt".into(),
                    scope,
                },
                &cancel,
            )
            .unwrap_err();
        assert_eq!(error.code, GitErrorCode::InvalidInput);
        assert!(!error.may_have_changed);
        assert!(!error.message.contains("SECRET_SENTINEL"));
    }
}

#[test]
fn file_comparison_rejects_a_corrupt_required_git_object_without_a_partial_pair() {
    use std::os::unix::fs::PermissionsExt;

    let demo = DemoGit::new();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::new(None).unwrap();
    let cancel = AtomicBool::new(false);
    let oid = demo
        .ok(["rev-parse", "HEAD:src/message.txt"])
        .trim()
        .to_owned();
    let object = demo
        .repo
        .join(".git/objects")
        .join(&oid[..2])
        .join(&oid[2..]);
    fs::set_permissions(&object, fs::Permissions::from_mode(0o600)).unwrap();
    fs::write(object, b"corrupted object bytes").unwrap();

    for scope in [GitComparisonScope::Staged, GitComparisonScope::Unstaged] {
        let error = service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::FileComparison {
                    path: "src/message.txt".into(),
                    scope,
                },
                &cancel,
            )
            .unwrap_err();
        assert_eq!(error.code, GitErrorCode::ToolFailed);
        assert!(!error.may_have_changed);
    }
}

#[test]
fn file_comparison_rejects_a_corrupt_index_checksum_without_a_partial_pair() {
    let demo = DemoGit::new();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::new(None).unwrap();
    let cancel = AtomicBool::new(false);
    let index = demo.repo.join(".git/index");
    let mut bytes = fs::read(&index).unwrap();
    *bytes.last_mut().expect("Git index checksum") ^= 0xff;
    fs::write(&index, bytes).unwrap();

    for scope in [GitComparisonScope::Staged, GitComparisonScope::Unstaged] {
        let error = service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::FileComparison {
                    path: "src/message.txt".into(),
                    scope,
                },
                &cancel,
            )
            .unwrap_err();
        assert_eq!(error.code, GitErrorCode::InvalidInput);
        assert!(!error.may_have_changed);
    }
}

#[test]
fn service_runs_status_diff_staging_and_commit() {
    let demo = DemoGit::new();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::new(Some(demo.remote.clone())).unwrap();
    let cancel = AtomicBool::new(false);
    let run = |request| {
        service
            .execute(&registry, "main", workspace.id(), request, &cancel)
            .unwrap()
    };
    fs::write(
        demo.repo.join("src/message.txt"),
        "service edit\nstable context\n",
    )
    .unwrap();
    let GitResponse::Status { entries } = run(GitRequest::Status {}) else {
        panic!("status response")
    };
    assert!(
        entries
            .iter()
            .any(|entry| entry.path == "src/message.txt" && entry.worktree == 'M')
    );
    let GitResponse::Diff { text } = run(GitRequest::Diff { staged: false }) else {
        panic!("diff response")
    };
    assert!(text.contains("+service edit"));
    run(GitRequest::Stage {
        paths: vec!["src/message.txt".into()],
    });
    run(GitRequest::Unstage {
        paths: vec!["src/message.txt".into()],
    });
    assert!(demo.ok(["diff", "--cached"]).is_empty());
    run(GitRequest::Stage {
        paths: vec!["src/message.txt".into()],
    });
    let GitResponse::Commit { oid, push_error } = run(GitRequest::Commit {
        message: "service commit".into(),
        push: false,
    }) else {
        panic!("commit response")
    };
    assert_eq!(oid, demo.ok(["rev-parse", "HEAD"]).trim());
    assert!(push_error.is_none());
    assert!(demo.ok(["status", "--porcelain=v1"]).is_empty());
}

#[test]
fn service_denies_untrusted_cross_window_and_unsafe_paths() {
    let demo = DemoGit::new();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::new(Some(demo.remote.clone())).unwrap();
    let cancel = AtomicBool::new(false);
    assert_eq!(
        service
            .execute(
                &registry,
                "other",
                workspace.id(),
                GitRequest::Status {},
                &cancel
            )
            .unwrap_err()
            .code,
        GitErrorCode::Unauthorized
    );
    registry
        .set_trust("main", workspace.id(), WorkspaceTrust::Untrusted)
        .unwrap();
    assert_eq!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::Status {},
                &cancel
            )
            .unwrap_err()
            .code,
        GitErrorCode::Untrusted
    );
    registry
        .set_trust("main", workspace.id(), WorkspaceTrust::Trusted)
        .unwrap();
    for path in [
        "../outside",
        "/etc/passwd",
        ".git/config",
        ":(top)*",
        "src/../../outside",
    ] {
        assert_eq!(
            service
                .execute(
                    &registry,
                    "main",
                    workspace.id(),
                    GitRequest::Stage {
                        paths: vec![path.into()]
                    },
                    &cancel
                )
                .unwrap_err()
                .code,
            GitErrorCode::InvalidInput
        );
    }
    std::os::unix::fs::symlink(&demo.root, demo.repo.join("escape")).unwrap();
    assert_eq!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::Stage {
                    paths: vec!["escape/remote.git/config".into()]
                },
                &cancel
            )
            .unwrap_err()
            .code,
        GitErrorCode::InvalidInput
    );
    cancel.store(true, Ordering::Release);
    assert_eq!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::Status {},
                &cancel
            )
            .unwrap_err()
            .code,
        GitErrorCode::Cancelled
    );
}

#[test]
fn service_syncs_local_remote_and_preserves_commit_when_push_fails() {
    let demo = DemoGit::new();
    let peer = demo.clone("service-peer");
    let (registry, workspace) = trusted(&demo);
    let service = GitService::new(Some(demo.remote.clone())).unwrap();
    let cancel = AtomicBool::new(false);
    let run = |request| {
        service
            .execute(&registry, "main", workspace.id(), request, &cancel)
            .unwrap()
    };
    fs::write(peer.join("peer.txt"), "peer\n").unwrap();
    assert!(demo.git_at(&peer, ["add", "peer.txt"]).status.success());
    assert!(
        demo.git_at(&peer, ["commit", "-m", "peer change"])
            .status
            .success()
    );
    assert!(
        demo.git_at(&peer, ["push", "origin", "main"])
            .status
            .success()
    );
    run(GitRequest::Pull {});
    assert_eq!(
        fs::read_to_string(demo.repo.join("peer.txt")).unwrap(),
        "peer\n"
    );
    fs::write(demo.repo.join("local.txt"), "local\n").unwrap();
    run(GitRequest::Stage {
        paths: vec!["local.txt".into()],
    });
    run(GitRequest::Commit {
        message: "local success".into(),
        push: true,
    });
    assert!(
        demo.git_at(&peer, ["pull", "--ff-only", "origin", "main"])
            .status
            .success()
    );
    fs::write(peer.join("peer.txt"), "peer advance\n").unwrap();
    assert!(
        demo.git_at(&peer, ["commit", "-am", "peer advance"])
            .status
            .success()
    );
    assert!(
        demo.git_at(&peer, ["push", "origin", "main"])
            .status
            .success()
    );
    fs::write(demo.repo.join("local.txt"), "second local\n").unwrap();
    run(GitRequest::Stage {
        paths: vec!["local.txt".into()],
    });
    let GitResponse::Commit { oid, push_error } = run(GitRequest::Commit {
        message: "preserve this commit".into(),
        push: true,
    }) else {
        panic!("commit response")
    };
    let error = push_error.expect("push rejection must be visible");
    assert_eq!(error.code, GitErrorCode::ToolFailed);
    assert!(error.exit_code.is_some_and(|code| code != 0));
    assert_eq!(oid, demo.ok(["rev-parse", "HEAD"]).trim());
    assert_eq!(
        demo.ok(["log", "-1", "--format=%s"]).trim(),
        "preserve this commit"
    );
}

#[test]
fn service_cancels_hook_and_serializes_across_windows() {
    use std::{
        os::unix::fs::PermissionsExt,
        thread,
        time::{Duration, Instant},
    };
    let demo = DemoGit::new();
    let (registry, workspace) = trusted(&demo);
    let second = registry
        .open(
            "other",
            demo.repo.clone(),
            WorkspaceTarget {
                php_target: "7.0".into(),
                laravel_major: None,
            },
        )
        .unwrap();
    registry
        .set_trust("other", second.id(), WorkspaceTrust::Trusted)
        .unwrap();
    let service = GitService::default();
    let cancel = AtomicBool::new(false);
    fs::write(demo.repo.join("src/message.txt"), "staged content\n").unwrap();
    service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::Stage {
                paths: vec!["src/message.txt".into()],
            },
            &cancel,
        )
        .unwrap();
    let hook = demo.repo.join(".git/hooks/pre-commit");
    fs::write(&hook, "#!/bin/sh\necho $$ > hook.pid\nsleep 30\n").unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o700)).unwrap();
    let wait_cancel = AtomicBool::new(false);
    let wait_done = AtomicBool::new(false);
    thread::scope(|scope| {
        let commit = scope.spawn(|| {
            service.execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::Commit {
                    message: "cancelled".into(),
                    push: false,
                },
                &cancel,
            )
        });
        let deadline = Instant::now() + Duration::from_secs(3);
        while !demo.repo.join("hook.pid").exists() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        assert!(demo.repo.join("hook.pid").exists(), "hook started");
        let waiter = scope.spawn(|| {
            let result = service.execute(
                &registry,
                "other",
                second.id(),
                GitRequest::Status {},
                &wait_cancel,
            );
            wait_done.store(true, Ordering::Release);
            result
        });
        thread::sleep(Duration::from_millis(100));
        assert!(
            !wait_done.load(Ordering::Acquire),
            "same-repo read must wait for mutation"
        );
        wait_cancel.store(true, Ordering::Release);
        assert_eq!(
            waiter.join().unwrap().unwrap_err().code,
            GitErrorCode::Cancelled
        );
        cancel.store(true, Ordering::Release);
        let error = commit.join().unwrap().unwrap_err();
        assert_eq!(error.code, GitErrorCode::Cancelled);
        assert!(error.may_have_changed);
    });
    let pid = fs::read_to_string(demo.repo.join("hook.pid")).unwrap();
    assert!(
        !Path::new(&format!("/proc/{}", pid.trim())).exists(),
        "hook collected"
    );
    assert!(
        demo.ok(["diff", "--cached"]).contains("+staged content"),
        "cancel is not rollback"
    );
}

#[test]
fn service_limits_output_and_handles_literal_and_deleted_paths() {
    let demo = DemoGit::new();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::default();
    let cancel = AtomicBool::new(false);
    for name in ["-literal.txt", "[name].txt", "linha\nç.txt"] {
        fs::write(demo.repo.join(name), "literal content\n").unwrap();
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::Stage {
                    paths: vec![name.into()],
                },
                &cancel,
            )
            .unwrap();
    }
    fs::remove_file(demo.repo.join("src/message.txt")).unwrap();
    service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::Stage {
                paths: vec!["src/message.txt".into()],
            },
            &cancel,
        )
        .unwrap();
    let GitResponse::Status { entries } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::Status {},
            &cancel,
        )
        .unwrap()
    else {
        panic!("status")
    };
    assert!(entries.iter().any(|e| e.path == "linha\nç.txt"));
    assert!(
        entries
            .iter()
            .any(|e| e.path == "src/message.txt" && e.index == 'D')
    );
    service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::Unstage {
                paths: vec!["src/message.txt".into()],
            },
            &cancel,
        )
        .unwrap();
    fs::write(
        demo.repo.join("src/message.txt"),
        vec![b'x'; 5 * 1024 * 1024],
    )
    .unwrap();
    assert_eq!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::Diff { staged: false },
                &cancel
            )
            .unwrap_err()
            .code,
        GitErrorCode::LimitExceeded
    );
}

#[test]
fn service_reports_merge_conflict_and_preserves_local_commit() {
    let demo = DemoGit::new();
    let peer = demo.clone("conflict-peer");
    let (registry, workspace) = trusted(&demo);
    let service = GitService::new(Some(demo.remote.clone())).unwrap();
    let cancel = AtomicBool::new(false);
    fs::write(demo.repo.join("src/message.txt"), "local\n").unwrap();
    demo.ok(["commit", "-am", "local conflict"]);
    fs::write(peer.join("src/message.txt"), "peer\n").unwrap();
    assert!(
        demo.git_at(&peer, ["commit", "-am", "peer conflict"])
            .status
            .success()
    );
    assert!(
        demo.git_at(&peer, ["push", "origin", "main"])
            .status
            .success()
    );
    let error = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::Pull {},
            &cancel,
        )
        .unwrap_err();
    assert_eq!(error.code, GitErrorCode::ToolFailed);
    assert!(error.may_have_changed);
    assert!(
        demo.ok(["status", "--porcelain=v1"])
            .contains("UU src/message.txt")
    );
    assert_eq!(
        demo.ok(["log", "-1", "--format=%s"]).trim(),
        "local conflict"
    );
}

#[test]
fn service_keeps_pinned_root_and_rejects_url_rewriting() {
    let demo = DemoGit::new();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::new(Some(demo.remote.clone())).unwrap();
    let cancel = AtomicBool::new(false);
    demo.ok([
        "config",
        "url.https://example.invalid/.insteadOf",
        demo.remote.to_str().unwrap(),
    ]);
    assert_eq!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::Push {},
                &cancel
            )
            .unwrap_err()
            .code,
        GitErrorCode::InvalidInput
    );
    let renamed = demo.root.join("renamed");
    fs::rename(&demo.repo, &renamed).unwrap();
    fs::create_dir(&demo.repo).unwrap();
    fs::write(demo.repo.join("sentinel.txt"), "untouched\n").unwrap();
    fs::write(renamed.join("src/message.txt"), "pinned root\n").unwrap();
    service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::Stage {
                paths: vec!["src/message.txt".into()],
            },
            &cancel,
        )
        .unwrap();
    let output = demo.git_at(&renamed, ["diff", "--cached"]);
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("+pinned root"));
    assert_eq!(
        fs::read_to_string(demo.repo.join("sentinel.txt")).unwrap(),
        "untouched\n"
    );
}

#[test]
fn service_redacts_hook_errors_and_keeps_exit_code() {
    use std::os::unix::fs::PermissionsExt;
    let demo = DemoGit::new();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::default();
    let cancel = AtomicBool::new(false);
    fs::write(demo.repo.join("src/message.txt"), "hook failure\n").unwrap();
    service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::Stage {
                paths: vec!["src/message.txt".into()],
            },
            &cancel,
        )
        .unwrap();
    let hook = demo.repo.join(".git/hooks/pre-commit");
    fs::write(
        &hook,
        "#!/bin/sh\necho 'API_KEY=arp-fake-git-secret' >&2\nexit 42\n",
    )
    .unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o700)).unwrap();
    let error = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::Commit {
                message: "rejected by hook".into(),
                push: false,
            },
            &cancel,
        )
        .unwrap_err();
    assert_eq!(error.code, GitErrorCode::ToolFailed);
    assert!(error.exit_code.is_some_and(|code| code != 0));
    assert!(
        !serde_json::to_string(&error)
            .unwrap()
            .contains("arp-fake-git-secret")
    );
    assert_eq!(
        demo.ok(["log", "-1", "--format=%s"]).trim(),
        "fixture inicial"
    );
}

#[test]
fn configured_remote_is_scoped_to_workspace_and_requests_deny_extra_arguments() {
    let demo = DemoGit::new();
    let (registry, workspace) = trusted(&demo);
    let other = registry
        .open(
            "other",
            demo.repo.clone(),
            WorkspaceTarget {
                php_target: "7.0".into(),
                laravel_major: None,
            },
        )
        .unwrap();
    registry
        .set_trust("other", other.id(), WorkspaceTrust::Trusted)
        .unwrap();
    let service = GitService::default();
    service
        .configure_local_remote(&registry, "main", workspace.id(), demo.remote.clone())
        .unwrap();
    let cancel = AtomicBool::new(false);
    service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::Push {},
            &cancel,
        )
        .unwrap();
    assert_eq!(
        service
            .execute(&registry, "other", other.id(), GitRequest::Push {}, &cancel)
            .unwrap_err()
            .code,
        GitErrorCode::InvalidInput
    );
    service.forget_workspace(workspace.id()).unwrap();
    assert_eq!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::Push {},
                &cancel
            )
            .unwrap_err()
            .code,
        GitErrorCode::InvalidInput
    );
    assert!(
        serde_json::from_value::<GitRequest>(
            serde_json::json!({ "type": "push", "args": ["--force"] })
        )
        .is_err()
    );
    assert!(
        serde_json::from_value::<GitRequest>(
            serde_json::json!({ "type": "exec", "command": "sh" })
        )
        .is_err()
    );
}

#[test]
fn raw_staged_snapshot_is_not_available_to_ipc_deserialization() {
    assert!(
        serde_json::from_value::<GitRequest>(serde_json::json!({ "type": "stagedSnapshot" }))
            .is_err()
    );
}

#[test]
fn local_branches_and_commit_comparison_use_opaque_ids_and_private_snapshots() {
    let demo = DemoGit::new();
    fs::write(demo.repo.join("notes.txt"), "base notes\n").unwrap();
    demo.ok(["add", "--", "notes.txt"]);
    demo.ok(["commit", "-m", "add notes"]);
    demo.ok(["switch", "-c", "feature/changes"]);
    fs::create_dir_all(demo.repo.join("docs")).unwrap();
    demo.ok(["mv", "src/message.txt", "docs/message.txt"]);
    fs::write(demo.repo.join("notes.txt"), "feature version\n").unwrap();
    demo.ok(["add", "--", "notes.txt"]);
    demo.ok(["commit", "-m", "feature change"]);
    demo.ok(["switch", "main"]);
    let original_head = demo.ok(["rev-parse", "HEAD"]);
    let original_status = demo.ok(["status", "--porcelain=v1"]);
    let (registry, workspace) = trusted(&demo);
    let service = GitService::default();
    let cancel = AtomicBool::new(false);

    let GitResponse::LocalBranches { session, branches } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalBranches {},
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected local branches");
    };
    let ids = branches
        .iter()
        .map(|branch| (branch.name.as_str(), branch.id.as_str()))
        .collect::<std::collections::HashMap<_, _>>();
    assert_eq!(ids.len(), 2, "remote-tracking refs are excluded");
    assert!(ids.contains_key("main"));
    assert!(ids.contains_key("feature/changes"));
    assert!(ids.values().all(|id| id.len() == 32));

    let other_window = registry
        .open(
            "other",
            demo.repo.clone(),
            WorkspaceTarget {
                php_target: "7.0".into(),
                laravel_major: None,
            },
        )
        .unwrap();
    registry
        .set_trust("other", other_window.id(), WorkspaceTrust::Trusted)
        .unwrap();
    assert_eq!(
        service
            .execute(
                &registry,
                "other",
                other_window.id(),
                GitRequest::CompareBranches {
                    session: session.clone(),
                    left_branch_id: ids["feature/changes"].to_owned(),
                    right_branch_id: ids["main"].to_owned(),
                },
                &cancel,
            )
            .unwrap_err()
            .code,
        GitErrorCode::Stale,
        "branch session cannot be replayed in another window"
    );

    let GitResponse::BranchComparison {
        comparison_id,
        files,
        next_cursor: None,
        ..
    } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::CompareBranches {
                session: session.clone(),
                left_branch_id: ids["feature/changes"].to_owned(),
                right_branch_id: ids["main"].to_owned(),
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected branch comparison");
    };
    assert_eq!(files.len(), 2);
    assert!(
        files
            .iter()
            .any(|file| file.status == "M" && file.path == "notes.txt")
    );
    let rename = files
        .iter()
        .find(|file| file.status.starts_with('R'))
        .expect("rename is detected");
    assert_eq!(rename.path, "src/message.txt");
    assert_eq!(rename.original_path.as_deref(), Some("docs/message.txt"));

    let GitResponse::CommitFileComparison { left, right, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::CompareBranchFile {
                session: session.clone(),
                comparison_id,
                file_id: rename.id.clone(),
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected commit file comparison");
    };
    assert_eq!(
        left.text.as_deref(),
        Some("original line\nstable context\n")
    );
    assert_eq!(
        right.text.as_deref(),
        Some("original line\nstable context\n")
    );
    assert_eq!(demo.ok(["rev-parse", "HEAD"]), original_head);
    assert_eq!(demo.ok(["status", "--porcelain=v1"]), original_status);

    assert_eq!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::CompareBranches {
                    session: "HEAD".into(),
                    left_branch_id: ids["feature/changes"].to_owned(),
                    right_branch_id: ids["main"].to_owned(),
                },
                &cancel,
            )
            .unwrap_err()
            .code,
        GitErrorCode::Stale
    );
    assert!(
        serde_json::from_value::<GitRequest>(serde_json::json!({
            "type": "compareBranches",
            "session": session,
            "leftBranchId": "a",
            "rightBranchId": "b",
            "leftOid": "HEAD"
        }))
        .is_err()
    );

    registry
        .set_trust("main", workspace.id(), WorkspaceTrust::Untrusted)
        .unwrap();
    assert_eq!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::CompareBranches {
                    session: session.clone(),
                    left_branch_id: ids["feature/changes"].to_owned(),
                    right_branch_id: ids["main"].to_owned(),
                },
                &cancel,
            )
            .unwrap_err()
            .code,
        GitErrorCode::Untrusted
    );
    registry
        .set_trust("main", workspace.id(), WorkspaceTrust::Trusted)
        .unwrap();
    assert_eq!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::CompareBranches {
                    session,
                    left_branch_id: ids["feature/changes"].to_owned(),
                    right_branch_id: ids["main"].to_owned(),
                },
                &cancel,
            )
            .unwrap_err()
            .code,
        GitErrorCode::Stale,
        "revoking and restoring trust invalidates old branch sessions"
    );
}

#[test]
fn confirmed_branch_creation_uses_an_opaque_base_and_preserves_head_and_worktree() {
    let demo = DemoGit::new();
    let head_before = demo.ok(["rev-parse", "HEAD"]);
    let index_before = fs::read(demo.repo.join(".git/index")).unwrap();
    fs::write(demo.repo.join("untracked-preview.txt"), "keep this file\n").unwrap();
    let status_before = demo.ok(["status", "--porcelain=v1"]);
    let (registry, workspace) = trusted(&demo);
    let service = GitService::default();
    let cancel = AtomicBool::new(false);
    let GitResponse::LocalBranches { session, branches } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalBranches {},
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected local branches");
    };
    let main = branches
        .iter()
        .find(|branch| branch.name == "main")
        .unwrap();
    assert!(main.is_head);
    for invalid_name in [
        "",
        "-option",
        "bad..name",
        "feature/.hidden",
        "foo.lock",
        "foo//bar",
        "bad name",
    ] {
        assert_eq!(
            service
                .execute(
                    &registry,
                    "main",
                    workspace.id(),
                    GitRequest::PreviewBranchCreate {
                        session: session.clone(),
                        name: invalid_name.into(),
                        base_branch_id: main.id.clone(),
                    },
                    &cancel,
                )
                .unwrap_err()
                .code,
            GitErrorCode::InvalidInput,
            "invalid branch name must fail before confirmation"
        );
    }
    let GitResponse::BranchMutationPreview {
        session: preview_session,
        confirmation_id,
        kind,
        branch_name,
        base_branch,
        worktree_change_count,
        ..
    } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::PreviewBranchCreate {
                session: session.clone(),
                name: "feature/safe-create".into(),
                base_branch_id: main.id.clone(),
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected branch creation preview");
    };
    assert_eq!(kind, BranchMutationKind::Create);
    assert_eq!(preview_session, session);
    assert_eq!(branch_name, "feature/safe-create");
    assert_eq!(base_branch.as_deref(), Some("main"));
    assert_eq!(worktree_change_count, 1);

    let other_window = registry
        .open(
            "other",
            demo.repo.clone(),
            WorkspaceTarget {
                php_target: "7.0".into(),
                laravel_major: None,
            },
        )
        .unwrap();
    registry
        .set_trust("other", other_window.id(), WorkspaceTrust::Trusted)
        .unwrap();
    assert_eq!(
        service
            .execute(
                &registry,
                "other",
                other_window.id(),
                GitRequest::ConfirmBranchMutation {
                    session: session.clone(),
                    confirmation_id: confirmation_id.clone(),
                },
                &cancel,
            )
            .unwrap_err()
            .code,
        GitErrorCode::Stale,
        "confirmation must remain scoped to its owner window"
    );

    let cancelled = AtomicBool::new(true);
    assert_eq!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::ConfirmBranchMutation {
                    session: session.clone(),
                    confirmation_id,
                },
                &cancelled,
            )
            .unwrap_err()
            .code,
        GitErrorCode::Cancelled,
        "cancellation before the mutation point leaves the branch unchanged"
    );
    assert_eq!(demo.ok(["rev-parse", "HEAD"]), head_before);
    assert!(
        !demo
            .repo
            .join(".git/refs/heads/feature/safe-create")
            .exists()
    );

    let GitResponse::BranchMutationPreview {
        confirmation_id, ..
    } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::PreviewBranchCreate {
                session: session.clone(),
                name: "feature/safe-create".into(),
                base_branch_id: main.id.clone(),
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected refreshed creation preview");
    };

    let GitResponse::BranchMutationResult {
        kind,
        branch_name,
        head_changed,
    } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::ConfirmBranchMutation {
                session: session.clone(),
                confirmation_id: confirmation_id.clone(),
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected branch creation result");
    };
    assert_eq!(kind, BranchMutationKind::Create);
    assert_eq!(branch_name, "feature/safe-create");
    assert!(!head_changed);
    assert_eq!(demo.ok(["rev-parse", "HEAD"]), head_before);
    assert_eq!(demo.ok(["rev-parse", "feature/safe-create"]), head_before);
    assert_eq!(
        fs::read(demo.repo.join(".git/index")).unwrap(),
        index_before
    );
    assert_eq!(demo.ok(["status", "--porcelain=v1"]), status_before);
    assert_eq!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::ConfirmBranchMutation {
                    session,
                    confirmation_id,
                },
                &cancel,
            )
            .unwrap_err()
            .code,
        GitErrorCode::Stale,
        "confirmation is single use and the branch session is invalidated"
    );
}

#[test]
fn confirmed_branch_switch_requires_clean_state_and_rechecks_the_preview() {
    let demo = DemoGit::new();
    demo.ok(["switch", "-c", "feature/switch-target"]);
    fs::write(demo.repo.join("src/feature.txt"), "feature contents\n").unwrap();
    demo.ok(["add", "--", "src/feature.txt"]);
    demo.ok(["commit", "-m", "feature tip"]);
    let target_head = demo.ok(["rev-parse", "HEAD"]);
    demo.ok(["switch", "main"]);
    let main_head = demo.ok(["rev-parse", "HEAD"]);
    let index_before = fs::read(demo.repo.join(".git/index")).unwrap();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::default();
    let cancel = AtomicBool::new(false);
    let GitResponse::LocalBranches { session, branches } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalBranches {},
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected local branches");
    };
    let feature = branches
        .iter()
        .find(|branch| branch.name == "feature/switch-target")
        .unwrap();
    let main = branches
        .iter()
        .find(|branch| branch.name == "main")
        .unwrap();
    assert!(main.is_head);
    assert!(!feature.is_head);

    fs::write(demo.repo.join("dirty.txt"), "user change\n").unwrap();
    assert_eq!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::PreviewBranchSwitch {
                    session: session.clone(),
                    target_branch_id: feature.id.clone(),
                },
                &cancel,
            )
            .unwrap_err()
            .code,
        GitErrorCode::InvalidInput,
        "switch preview refuses dirty worktrees"
    );
    fs::remove_file(demo.repo.join("dirty.txt")).unwrap();

    let GitResponse::BranchMutationPreview {
        confirmation_id,
        kind,
        branch_name,
        current_branch,
        worktree_change_count,
        ..
    } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::PreviewBranchSwitch {
                session: session.clone(),
                target_branch_id: feature.id.clone(),
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected branch switch preview");
    };
    assert_eq!(kind, BranchMutationKind::Switch);
    assert_eq!(branch_name, "feature/switch-target");
    assert_eq!(current_branch.as_deref(), Some("main"));
    assert_eq!(worktree_change_count, 0);

    fs::write(
        demo.repo.join("changed-after-preview.txt"),
        "stale preview\n",
    )
    .unwrap();
    assert_eq!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::ConfirmBranchMutation {
                    session: session.clone(),
                    confirmation_id,
                },
                &cancel,
            )
            .unwrap_err()
            .code,
        GitErrorCode::Stale,
        "worktree status changes after preview require a new confirmation"
    );
    fs::remove_file(demo.repo.join("changed-after-preview.txt")).unwrap();
    let GitResponse::BranchMutationPreview {
        confirmation_id, ..
    } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::PreviewBranchSwitch {
                session: session.clone(),
                target_branch_id: feature.id.clone(),
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected new branch switch preview after worktree refresh");
    };

    let target_tree = demo.ok(["rev-parse", "feature/switch-target^{tree}"]);
    let advanced_head = demo.ok([
        "commit-tree",
        target_tree.trim(),
        "-p",
        target_head.trim(),
        "-m",
        "advance target during confirmation",
    ]);
    demo.ok([
        "branch",
        "--force",
        "feature/switch-target",
        advanced_head.trim(),
    ]);
    assert_eq!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::ConfirmBranchMutation {
                    session: session.clone(),
                    confirmation_id,
                },
                &cancel,
            )
            .unwrap_err()
            .code,
        GitErrorCode::Stale,
        "a target ref moved after preview and must be confirmed again"
    );
    assert_eq!(demo.ok(["rev-parse", "HEAD"]), main_head);

    let GitResponse::LocalBranches {
        session: refreshed_session,
        branches: refreshed_branches,
    } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalBranches {},
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected refreshed local branches");
    };
    let refreshed_feature = refreshed_branches
        .iter()
        .find(|branch| branch.name == "feature/switch-target")
        .unwrap();
    let GitResponse::BranchMutationPreview {
        confirmation_id, ..
    } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::PreviewBranchSwitch {
                session: refreshed_session.clone(),
                target_branch_id: refreshed_feature.id.clone(),
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected refreshed branch switch preview");
    };

    let GitResponse::BranchMutationResult {
        kind,
        branch_name,
        head_changed,
    } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::ConfirmBranchMutation {
                session: refreshed_session,
                confirmation_id,
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected branch switch result");
    };
    assert_eq!(kind, BranchMutationKind::Switch);
    assert_eq!(branch_name, "feature/switch-target");
    assert!(head_changed);
    assert_eq!(
        demo.ok(["symbolic-ref", "--short", "HEAD"]).trim(),
        branch_name
    );
    assert_eq!(demo.ok(["rev-parse", "HEAD"]), advanced_head);
    assert_eq!(
        fs::read_to_string(demo.repo.join("src/feature.txt")).unwrap(),
        "feature contents\n"
    );
    assert!(demo.ok(["status", "--porcelain=v1"]).is_empty());
    assert_ne!(
        fs::read(demo.repo.join(".git/index")).unwrap(),
        index_before
    );
    assert_ne!(main_head, target_head);
}

#[test]
fn branch_mutation_preview_rejects_git_operations_in_progress() {
    let demo = DemoGit::new();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::default();
    let cancel = AtomicBool::new(false);
    let GitResponse::LocalBranches { session, branches } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalBranches {},
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected local branches");
    };
    let main = branches
        .iter()
        .find(|branch| branch.name == "main")
        .unwrap();

    fs::create_dir(demo.repo.join(".git/sequencer")).unwrap();
    for request in [
        GitRequest::PreviewBranchCreate {
            session: session.clone(),
            name: "feature/blocked".into(),
            base_branch_id: main.id.clone(),
        },
        GitRequest::PreviewBranchSwitch {
            session: session.clone(),
            target_branch_id: main.id.clone(),
        },
    ] {
        let error = service
            .execute(&registry, "main", workspace.id(), request, &cancel)
            .unwrap_err();
        assert_eq!(error.code, GitErrorCode::InvalidInput);
        assert!(error.message.contains("operação Git em andamento"));
    }
    fs::remove_dir(demo.repo.join(".git/sequencer")).unwrap();
}

#[test]
fn branch_comparison_is_invalidated_when_any_local_ref_changes() {
    let demo = DemoGit::new();
    demo.ok(["branch", "feature"]);
    let (registry, workspace) = trusted(&demo);
    let service = GitService::default();
    let cancel = AtomicBool::new(false);
    let GitResponse::LocalBranches { session, branches } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalBranches {},
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected local branches");
    };
    let ids = branches
        .iter()
        .map(|branch| (branch.name.as_str(), branch.id.as_str()))
        .collect::<std::collections::HashMap<_, _>>();
    demo.ok(["commit", "--allow-empty", "-m", "advance main"]);
    demo.ok(["branch", "--force", "feature", "HEAD"]);
    let error = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::CompareBranches {
                session,
                left_branch_id: ids["main"].into(),
                right_branch_id: ids["feature"].into(),
            },
            &cancel,
        )
        .unwrap_err();
    assert_eq!(error.code, GitErrorCode::Stale);
}

#[test]
fn branch_comparison_file_pages_are_bounded_and_cursors_are_single_use() {
    let demo = DemoGit::new();
    demo.ok(["switch", "-c", "many-files"]);
    fs::create_dir_all(demo.repo.join("page")).unwrap();
    for index in 0..51 {
        fs::write(
            demo.repo.join(format!("page/file-{index:02}.txt")),
            format!("value {index}\n"),
        )
        .unwrap();
    }
    demo.ok(["add", "--", "page"]);
    demo.ok(["commit", "-m", "add many files"]);
    demo.ok(["switch", "main"]);
    let (registry, workspace) = trusted(&demo);
    let service = GitService::default();
    let cancel = AtomicBool::new(false);
    let GitResponse::LocalBranches { session, branches } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalBranches {},
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected local branches");
    };
    let ids = branches
        .iter()
        .map(|branch| (branch.name.as_str(), branch.id.as_str()))
        .collect::<std::collections::HashMap<_, _>>();
    let GitResponse::BranchComparison {
        comparison_id,
        files: first,
        next_cursor: Some(cursor),
        ..
    } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::CompareBranches {
                session: session.clone(),
                left_branch_id: ids["main"].into(),
                right_branch_id: ids["many-files"].into(),
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected paginated branch comparison");
    };
    assert_eq!(first.len(), 50);
    let GitResponse::BranchComparison {
        files: last,
        next_cursor: None,
        ..
    } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::CompareBranchesNext {
                session: session.clone(),
                comparison_id: comparison_id.clone(),
                cursor: cursor.clone(),
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected final branch comparison page");
    };
    assert_eq!(last.len(), 1);
    assert_eq!(last[0].path, "page/file-50.txt");
    assert_eq!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::CompareBranchesNext {
                    session,
                    comparison_id,
                    cursor,
                },
                &cancel,
            )
            .unwrap_err()
            .code,
        GitErrorCode::Stale
    );
}

#[test]
fn branch_tips_are_validated_as_commits_for_sha256_repositories() {
    let demo = DemoGit::with_format("sha256");
    demo.ok(["switch", "-c", "sha256-feature"]);
    fs::write(demo.repo.join("src/message.txt"), "sha256 feature\n").unwrap();
    demo.ok(["add", "--", "src/message.txt"]);
    demo.ok(["commit", "-m", "feature"]);
    demo.ok(["switch", "main"]);
    let (registry, workspace) = trusted(&demo);
    let service = GitService::default();
    let cancel = AtomicBool::new(false);
    let GitResponse::LocalBranches { session, branches } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalBranches {},
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected SHA-256 branches");
    };
    let ids = branches
        .iter()
        .map(|branch| (branch.name.as_str(), branch.id.as_str()))
        .collect::<std::collections::HashMap<_, _>>();
    let GitResponse::BranchComparison { files, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::CompareBranches {
                session,
                left_branch_id: ids["main"].into(),
                right_branch_id: ids["sha256-feature"].into(),
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected SHA-256 comparison");
    };
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, "src/message.txt");
    assert_eq!(files[0].status, "M");
}

#[test]
fn conflict_resolution_reads_opaque_stages_and_updates_only_the_selected_file() {
    exercise_conflict_resolution(DemoGit::new());
}

#[test]
fn conflict_resolution_supports_sha256_repositories() {
    exercise_conflict_resolution(DemoGit::with_format("sha256"));
}

fn exercise_conflict_resolution(demo: DemoGit) {
    fs::write(demo.repo.join("src/untouched.txt"), "do not change\n").unwrap();
    demo.ok(["add", "--", "src/untouched.txt"]);
    demo.ok(["commit", "-m", "unrelated file"]);
    demo.ok(["switch", "-c", "incoming"]);
    fs::write(
        demo.repo.join("src/message.txt"),
        "theirs line\nstable context\n",
    )
    .unwrap();
    demo.ok(["add", "--", "src/message.txt"]);
    demo.ok(["commit", "-m", "incoming change"]);
    demo.ok(["switch", "main"]);
    fs::write(
        demo.repo.join("src/message.txt"),
        "ours line\nstable context\n",
    )
    .unwrap();
    demo.ok(["add", "--", "src/message.txt"]);
    demo.ok(["commit", "-m", "local change"]);
    let merge = demo.git(["merge", "incoming"]);
    assert!(
        !merge.status.success(),
        "fixture should have a content conflict"
    );
    let untouched_before = demo.ok(["ls-files", "--stage", "--", "src/untouched.txt"]);
    let (registry, workspace) = trusted(&demo);
    let service = GitService::with_recovery_dir(demo.root.join("private-state/recovery")).unwrap();
    let cancel = AtomicBool::new(false);
    let GitResponse::LocalBranches { session, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalBranches {},
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected local branch session");
    };
    let GitResponse::LocalConflicts { conflicts, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalConflicts {
                session: session.clone(),
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected conflict list");
    };
    assert_eq!(conflicts.len(), 1);
    assert!(conflicts[0].supported);
    assert_eq!(conflicts[0].path, "src/message.txt");
    let conflict_id = conflicts[0].id.clone();
    for (side, expected) in [
        (ConflictSide::Base, "original line\nstable context\n"),
        (ConflictSide::Ours, "ours line\nstable context\n"),
        (ConflictSide::Theirs, "theirs line\nstable context\n"),
    ] {
        let GitResponse::ConflictSide { text, .. } = service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::ReadConflictSide {
                    session: session.clone(),
                    conflict_id: conflict_id.clone(),
                    side,
                },
                &cancel,
            )
            .unwrap()
        else {
            panic!("expected conflict stage text");
        };
        assert_eq!(text, expected);
    }

    let original_worktree = fs::read(demo.repo.join("src/message.txt")).unwrap();
    let stale_preview = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::PreviewConflictResolution {
                session: session.clone(),
                conflict_id: conflict_id.clone(),
                resolved_text: "resolved line\nstable context\n".into(),
            },
            &cancel,
        )
        .unwrap();
    let GitResponse::ConflictResolutionPreview {
        confirmation_id, ..
    } = stale_preview
    else {
        panic!("expected conflict resolution preview");
    };
    cancel.store(true, std::sync::atomic::Ordering::Release);
    assert_eq!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::ConfirmConflictResolution {
                    session: session.clone(),
                    confirmation_id: confirmation_id.clone(),
                },
                &cancel,
            )
            .unwrap_err()
            .code,
        GitErrorCode::Cancelled
    );
    cancel.store(false, std::sync::atomic::Ordering::Release);
    fs::write(
        demo.repo.join("src/message.txt"),
        b"changed after preview\n",
    )
    .unwrap();
    assert_eq!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::ConfirmConflictResolution {
                    session: session.clone(),
                    confirmation_id,
                },
                &cancel,
            )
            .unwrap_err()
            .code,
        GitErrorCode::Stale
    );
    fs::write(demo.repo.join("src/message.txt"), &original_worktree).unwrap();

    let GitResponse::LocalBranches { session, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalBranches {},
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected refreshed session");
    };
    let GitResponse::LocalConflicts { conflicts, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalConflicts {
                session: session.clone(),
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected refreshed conflict list");
    };
    let GitResponse::ConflictResolutionPreview {
        confirmation_id, ..
    } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::PreviewConflictResolution {
                session: session.clone(),
                conflict_id: conflicts[0].id.clone(),
                resolved_text: "resolved line\nstable context\n".into(),
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected refreshed confirmation");
    };
    let index_before_race = fs::read(demo.repo.join(".git/index")).unwrap();
    fs::write(
        demo.repo.join("src/concurrent.txt"),
        "external index update\n",
    )
    .unwrap();
    demo.ok(["add", "--", "src/concurrent.txt"]);
    assert_eq!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::ConfirmConflictResolution {
                    session: session.clone(),
                    confirmation_id,
                },
                &cancel,
            )
            .unwrap_err()
            .code,
        GitErrorCode::Stale
    );
    assert!(
        !demo
            .ok(["ls-files", "--unmerged", "--", "src/message.txt"])
            .is_empty()
    );
    assert_ne!(
        fs::read(demo.repo.join(".git/index")).unwrap(),
        index_before_race
    );

    let GitResponse::LocalBranches { session, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalBranches {},
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected refreshed session after index change");
    };
    let GitResponse::LocalConflicts { conflicts, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalConflicts {
                session: session.clone(),
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected refreshed conflicts after index change");
    };
    let GitResponse::ConflictResolutionPreview {
        confirmation_id, ..
    } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::PreviewConflictResolution {
                session: session.clone(),
                conflict_id: conflicts[0].id.clone(),
                resolved_text: "resolved line\nstable context\n".into(),
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected confirmation after index refresh");
    };
    assert!(matches!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::ConfirmConflictResolution {
                    session,
                    confirmation_id,
                },
                &cancel,
            )
            .unwrap(),
        GitResponse::ConflictResolutionResult { .. }
    ));
    assert!(demo.ok(["ls-files", "--unmerged"]).is_empty());
    assert_eq!(
        demo.ok(["show", ":src/message.txt"]),
        "resolved line\nstable context\n"
    );
    assert_eq!(
        fs::read(demo.repo.join("src/message.txt")).unwrap(),
        b"resolved line\nstable context\n"
    );
    assert_eq!(
        demo.ok(["ls-files", "--stage", "--", "src/message.txt"])
            .matches(" 0\t")
            .count(),
        1
    );
    assert_eq!(
        demo.ok(["ls-files", "--stage", "--", "src/untouched.txt"]),
        untouched_before
    );
    assert!(
        !demo
            .ok(["ls-files", "--stage", "--", "src/message.txt"])
            .contains(" 1\t")
    );
}

#[test]
fn add_add_conflicts_are_reported_as_unsupported_and_never_mutated() {
    let demo = DemoGit::new();
    demo.ok(["switch", "-c", "incoming"]);
    fs::write(demo.repo.join("src/new-file.txt"), "incoming\n").unwrap();
    demo.ok(["add", "--", "src/new-file.txt"]);
    demo.ok(["commit", "-m", "incoming add"]);
    demo.ok(["switch", "main"]);
    fs::write(demo.repo.join("src/new-file.txt"), "local\n").unwrap();
    demo.ok(["add", "--", "src/new-file.txt"]);
    demo.ok(["commit", "-m", "local add"]);
    let merge = demo.git(["merge", "incoming"]);
    assert!(
        !merge.status.success(),
        "fixture should have add/add conflict"
    );
    let file_before = fs::read(demo.repo.join("src/new-file.txt")).unwrap();
    let index_before = fs::read(demo.repo.join(".git/index")).unwrap();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::with_recovery_dir(demo.root.join("private-state/recovery")).unwrap();
    let cancel = AtomicBool::new(false);
    let GitResponse::LocalBranches { session, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalBranches {},
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected local branches");
    };
    let GitResponse::LocalConflicts { conflicts, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalConflicts {
                session: session.clone(),
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected conflicts");
    };
    assert_eq!(conflicts.len(), 1);
    assert!(!conflicts[0].supported);
    assert!(conflicts[0].reason.as_deref().unwrap().contains("base"));
    assert_eq!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::ReadConflictSide {
                    session,
                    conflict_id: conflicts[0].id.clone(),
                    side: ConflictSide::Base,
                },
                &cancel,
            )
            .unwrap_err()
            .code,
        GitErrorCode::InvalidInput
    );
    assert_eq!(
        fs::read(demo.repo.join("src/new-file.txt")).unwrap(),
        file_before
    );
    assert_eq!(
        fs::read(demo.repo.join(".git/index")).unwrap(),
        index_before
    );
}

#[test]
fn binary_conflicts_are_reported_as_unsupported_and_never_mutated() {
    let demo = DemoGit::new();
    fs::write(demo.repo.join("src/binary.dat"), [0, 0x10, 0x20]).unwrap();
    demo.ok(["add", "--", "src/binary.dat"]);
    demo.ok(["commit", "-m", "binary base"]);
    demo.ok(["switch", "-c", "incoming"]);
    fs::write(demo.repo.join("src/binary.dat"), [0, 0x30, 0x40]).unwrap();
    demo.ok(["add", "--", "src/binary.dat"]);
    demo.ok(["commit", "-m", "binary incoming"]);
    demo.ok(["switch", "main"]);
    fs::write(demo.repo.join("src/binary.dat"), [0, 0x50, 0x60]).unwrap();
    demo.ok(["add", "--", "src/binary.dat"]);
    demo.ok(["commit", "-m", "binary local"]);
    assert!(!demo.git(["merge", "incoming"]).status.success());

    let file_before = fs::read(demo.repo.join("src/binary.dat")).unwrap();
    let index_before = fs::read(demo.repo.join(".git/index")).unwrap();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::with_recovery_dir(demo.root.join("private-state/recovery")).unwrap();
    let cancel = AtomicBool::new(false);
    let GitResponse::LocalBranches { session, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalBranches {},
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected local branches");
    };
    let GitResponse::LocalConflicts { conflicts, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalConflicts {
                session: session.clone(),
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected conflict list");
    };

    assert_eq!(conflicts.len(), 1);
    assert!(!conflicts[0].supported);
    assert!(
        conflicts[0]
            .reason
            .as_deref()
            .is_some_and(|reason| reason.to_lowercase().contains("texto"))
    );
    assert_eq!(
        fs::read(demo.repo.join("src/binary.dat")).unwrap(),
        file_before
    );
    assert_eq!(
        fs::read(demo.repo.join(".git/index")).unwrap(),
        index_before
    );
}

#[test]
fn oversized_conflicts_are_reported_as_unsupported_and_never_mutated() {
    let demo = DemoGit::new();
    let incoming = vec![b'i'; 1024 * 1024 + 1];
    let local = vec![b'l'; 1024 * 1024 + 1];
    demo.make_content_conflict("src/message.txt", &incoming, &local);
    let file_before = fs::read(demo.repo.join("src/message.txt")).unwrap();
    let index_before = fs::read(demo.repo.join(".git/index")).unwrap();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::with_recovery_dir(demo.root.join("private-state/recovery")).unwrap();
    let cancel = AtomicBool::new(false);
    let GitResponse::LocalBranches { session, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalBranches {},
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected local branches");
    };
    let GitResponse::LocalConflicts { conflicts, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalConflicts {
                session: session.clone(),
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected conflict list");
    };

    assert_eq!(conflicts.len(), 1);
    assert!(!conflicts[0].supported);
    assert_eq!(
        fs::read(demo.repo.join("src/message.txt")).unwrap(),
        file_before
    );
    assert_eq!(
        fs::read(demo.repo.join(".git/index")).unwrap(),
        index_before
    );
}

#[test]
fn changed_head_invalidates_a_conflict_confirmation_without_mutation() {
    let demo = DemoGit::new();
    demo.make_content_conflict(
        "src/message.txt",
        b"incoming line\nstable context\n",
        b"local line\nstable context\n",
    );
    let file_before = fs::read(demo.repo.join("src/message.txt")).unwrap();
    let index_before = fs::read(demo.repo.join(".git/index")).unwrap();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::with_recovery_dir(demo.root.join("private-state/recovery")).unwrap();
    let cancel = AtomicBool::new(false);
    let GitResponse::LocalBranches { session, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalBranches {},
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected local branches");
    };
    let GitResponse::LocalConflicts { conflicts, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalConflicts {
                session: session.clone(),
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected local conflicts");
    };
    let GitResponse::ConflictResolutionPreview {
        confirmation_id, ..
    } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::PreviewConflictResolution {
                session: session.clone(),
                conflict_id: conflicts[0].id.clone(),
                resolved_text: "resolved line\nstable context\n".into(),
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected conflict preview");
    };

    let previous_head = demo.ok(["rev-parse", "HEAD^"]);
    demo.ok(["update-ref", "refs/heads/main", previous_head.trim()]);
    assert_eq!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::ConfirmConflictResolution {
                    session,
                    confirmation_id,
                },
                &cancel,
            )
            .unwrap_err()
            .code,
        GitErrorCode::Stale
    );
    assert_eq!(
        fs::read(demo.repo.join("src/message.txt")).unwrap(),
        file_before
    );
    assert_eq!(
        fs::read(demo.repo.join(".git/index")).unwrap(),
        index_before
    );
}

#[test]
fn symlink_conflicts_are_reported_as_unsupported_and_never_mutated() {
    use std::os::unix::fs::symlink;

    let demo = DemoGit::new();
    demo.ok(["switch", "-c", "incoming"]);
    fs::remove_file(demo.repo.join("src/message.txt")).unwrap();
    symlink("incoming-target", demo.repo.join("src/message.txt")).unwrap();
    demo.ok(["add", "--", "src/message.txt"]);
    demo.ok(["commit", "-m", "incoming symlink"]);
    demo.ok(["switch", "main"]);
    fs::remove_file(demo.repo.join("src/message.txt")).unwrap();
    symlink("local-target", demo.repo.join("src/message.txt")).unwrap();
    demo.ok(["add", "--", "src/message.txt"]);
    demo.ok(["commit", "-m", "local symlink"]);
    assert!(!demo.git(["merge", "incoming"]).status.success());

    let file_before = fs::read_link(demo.repo.join("src/message.txt")).unwrap();
    let index_before = fs::read(demo.repo.join(".git/index")).unwrap();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::with_recovery_dir(demo.root.join("private-state/recovery")).unwrap();
    let cancel = AtomicBool::new(false);
    let GitResponse::LocalBranches { session, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalBranches {},
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected local branches");
    };
    let GitResponse::LocalConflicts { conflicts, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalConflicts {
                session: session.clone(),
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected conflict list");
    };

    assert_eq!(conflicts.len(), 1);
    assert!(!conflicts[0].supported);
    assert_eq!(
        fs::read_link(demo.repo.join("src/message.txt")).unwrap(),
        file_before
    );
    assert_eq!(
        fs::read(demo.repo.join(".git/index")).unwrap(),
        index_before
    );
}

#[test]
fn invalid_utf8_conflicts_are_reported_as_unsupported_and_never_mutated() {
    let demo = DemoGit::new();
    demo.make_content_conflict("src/message.txt", b"\xff incoming\n", b"\xfe local\n");
    let file_before = fs::read(demo.repo.join("src/message.txt")).unwrap();
    let index_before = fs::read(demo.repo.join(".git/index")).unwrap();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::with_recovery_dir(demo.root.join("private-state/recovery")).unwrap();
    let cancel = AtomicBool::new(false);
    let GitResponse::LocalBranches { session, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalBranches {},
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected local branches");
    };
    let GitResponse::LocalConflicts { conflicts, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalConflicts { session },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected conflicts");
    };
    assert_eq!(conflicts.len(), 1);
    assert!(!conflicts[0].supported);
    assert_eq!(
        fs::read(demo.repo.join("src/message.txt")).unwrap(),
        file_before
    );
    assert_eq!(
        fs::read(demo.repo.join(".git/index")).unwrap(),
        index_before
    );
}

#[test]
fn delete_modify_conflicts_are_reported_as_unsupported_and_never_mutated() {
    let demo = DemoGit::new();
    demo.make_delete_modify_conflict();
    let index_before = fs::read(demo.repo.join(".git/index")).unwrap();
    let unmerged_before = demo.git(["ls-files", "--unmerged", "-z"]).stdout;
    let (registry, workspace) = trusted(&demo);
    let service = GitService::with_recovery_dir(demo.root.join("private-state/recovery")).unwrap();
    let cancel = AtomicBool::new(false);
    let GitResponse::LocalBranches { session, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalBranches {},
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected local branches");
    };
    let GitResponse::LocalConflicts { conflicts, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalConflicts { session },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected conflicts");
    };
    assert!(!conflicts.is_empty());
    assert!(
        conflicts.iter().all(|conflict| !conflict.supported),
        "delete/modify conflict classification: {conflicts:?}"
    );
    assert_eq!(
        fs::read(demo.repo.join(".git/index")).unwrap(),
        index_before
    );
    assert_eq!(
        demo.git(["ls-files", "--unmerged", "-z"]).stdout,
        unmerged_before
    );
}

#[test]
fn rename_modify_conflicts_are_reported_as_unsupported_and_never_mutated() {
    let demo = DemoGit::new();
    demo.make_rename_modify_conflict();
    let index_before = fs::read(demo.repo.join(".git/index")).unwrap();
    let unmerged_before = demo.git(["ls-files", "--unmerged", "-z"]).stdout;
    let (registry, workspace) = trusted(&demo);
    let service = GitService::with_recovery_dir(demo.root.join("private-state/recovery")).unwrap();
    let cancel = AtomicBool::new(false);
    let GitResponse::LocalBranches { session, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalBranches {},
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected local branches");
    };
    let GitResponse::LocalConflicts { conflicts, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalConflicts {
                session: session.clone(),
            },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected conflicts");
    };
    assert!(!conflicts.is_empty());
    assert!(
        conflicts.iter().all(|conflict| !conflict.supported),
        "rename/modify conflict classification: {conflicts:?}"
    );
    let conflict_id = conflicts[0].id.clone();
    assert_eq!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::ReadConflictSide {
                    session: session.clone(),
                    conflict_id: conflict_id.clone(),
                    side: ConflictSide::Ours,
                },
                &cancel,
            )
            .unwrap_err()
            .code,
        GitErrorCode::InvalidInput
    );
    assert_eq!(
        service
            .execute(
                &registry,
                "main",
                workspace.id(),
                GitRequest::PreviewConflictResolution {
                    session,
                    conflict_id,
                    resolved_text: "attempted unsupported resolution\n".into(),
                },
                &cancel,
            )
            .unwrap_err()
            .code,
        GitErrorCode::InvalidInput
    );
    assert_eq!(
        fs::read(demo.repo.join(".git/index")).unwrap(),
        index_before
    );
    assert_eq!(
        demo.git(["ls-files", "--unmerged", "-z"]).stdout,
        unmerged_before
    );
}

#[test]
fn gitlink_conflicts_are_reported_as_unsupported_and_never_mutated() {
    let demo = DemoGit::new();
    let submodule_source = demo.root.join("submodule-source");
    fs::create_dir_all(&submodule_source).unwrap();
    let git_source = |args: &[&str]| {
        Command::new("git")
            .args(["-C", submodule_source.to_str().unwrap()])
            .args(args)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .unwrap()
    };
    let source_ok = |args: &[&str]| {
        let output = git_source(args);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
    };
    source_ok(&["init", "-qb", "main"]);
    source_ok(&["config", "user.name", "ArP Demo"]);
    source_ok(&["config", "user.email", "arp-demo@example.invalid"]);
    fs::write(submodule_source.join("file.txt"), "base\n").unwrap();
    source_ok(&["add", "file.txt"]);
    source_ok(&["commit", "-m", "submodule base"]);
    let base = source_ok(&["rev-parse", "HEAD"]);
    fs::write(submodule_source.join("file.txt"), "incoming\n").unwrap();
    source_ok(&["add", "file.txt"]);
    source_ok(&["commit", "-m", "submodule incoming"]);
    let incoming = source_ok(&["rev-parse", "HEAD"]);
    source_ok(&["checkout", "-q", &base]);
    fs::write(submodule_source.join("file.txt"), "local\n").unwrap();
    source_ok(&["add", "file.txt"]);
    source_ok(&["commit", "-m", "submodule local"]);
    let local = source_ok(&["rev-parse", "HEAD"]);

    let set_gitlink = |oid: &str| {
        let cacheinfo = format!("160000,{oid},src/submodule");
        demo.ok(["update-index", "--add", "--cacheinfo", &cacheinfo]);
    };
    set_gitlink(&base);
    demo.ok(["commit", "-m", "base gitlink"]);
    demo.ok(["switch", "-c", "incoming"]);
    set_gitlink(&incoming);
    demo.ok(["commit", "-m", "incoming gitlink"]);
    demo.ok(["switch", "main"]);
    set_gitlink(&local);
    demo.ok(["commit", "-m", "local gitlink"]);
    assert!(!demo.git(["merge", "incoming"]).status.success());

    let index_before = fs::read(demo.repo.join(".git/index")).unwrap();
    let unmerged_before = demo.git(["ls-files", "--unmerged", "-z"]).stdout;
    let (registry, workspace) = trusted(&demo);
    let service = GitService::with_recovery_dir(demo.root.join("private-state/recovery")).unwrap();
    let cancel = AtomicBool::new(false);
    let GitResponse::LocalBranches { session, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalBranches {},
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected local branches");
    };
    let GitResponse::LocalConflicts { conflicts, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalConflicts { session },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected conflict list");
    };
    assert!(!conflicts.is_empty());
    assert!(conflicts.iter().all(|conflict| !conflict.supported));
    assert_eq!(
        fs::read(demo.repo.join(".git/index")).unwrap(),
        index_before
    );
    assert_eq!(
        demo.git(["ls-files", "--unmerged", "-z"]).stdout,
        unmerged_before
    );
}

#[test]
fn symlink_parent_conflicts_are_rejected_without_reading_external_sentinels() {
    use std::os::unix::fs::symlink;

    let demo = DemoGit::new();
    let nested = demo.repo.join("src/nested");
    fs::create_dir(&nested).unwrap();
    fs::write(nested.join("file.txt"), "base content\n").unwrap();
    demo.ok(["add", "--", "src/nested/file.txt"]);
    demo.ok(["commit", "-m", "nested file base"]);
    let external = demo.root.join("outside");
    fs::create_dir(&external).unwrap();
    fs::write(external.join("file.txt"), "external sentinel\n").unwrap();

    demo.ok(["switch", "-c", "incoming"]);
    fs::remove_dir_all(&nested).unwrap();
    symlink("../../outside", &nested).unwrap();
    demo.ok(["add", "--", "src/nested"]);
    demo.ok(["commit", "-m", "replace directory with symlink"]);
    demo.ok(["switch", "main"]);
    fs::write(nested.join("file.txt"), "local change\n").unwrap();
    demo.ok(["add", "--", "src/nested/file.txt"]);
    demo.ok(["commit", "-m", "modify nested file"]);
    assert!(!demo.git(["merge", "incoming"]).status.success());

    let index_before = fs::read(demo.repo.join(".git/index")).unwrap();
    let unmerged_before = demo.git(["ls-files", "--unmerged", "-z"]).stdout;
    let sentinel_before = fs::read(external.join("file.txt")).unwrap();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::with_recovery_dir(demo.root.join("private-state/recovery")).unwrap();
    let cancel = AtomicBool::new(false);
    let GitResponse::LocalBranches { session, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalBranches {},
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected local branches");
    };
    let GitResponse::LocalConflicts { conflicts, .. } = service
        .execute(
            &registry,
            "main",
            workspace.id(),
            GitRequest::LocalConflicts { session },
            &cancel,
        )
        .unwrap()
    else {
        panic!("expected conflict list");
    };
    assert!(!conflicts.is_empty());
    assert!(conflicts.iter().all(|conflict| !conflict.supported));
    assert_eq!(
        fs::read(demo.repo.join(".git/index")).unwrap(),
        index_before
    );
    assert_eq!(
        demo.git(["ls-files", "--unmerged", "-z"]).stdout,
        unmerged_before
    );
    assert_eq!(
        fs::read(external.join("file.txt")).unwrap(),
        sentinel_before
    );
}

#[test]
fn upstream_head_pull_and_push_follow_the_branch_upstream_without_force() {
    let demo = DemoGit::new();
    let peer = demo.clone("upstream-peer");
    let (registry, workspace) = trusted(&demo);
    let service = GitService::new(None).unwrap();
    let cancel = AtomicBool::new(false);
    let run = |request| service.execute(&registry, "main", workspace.id(), request, &cancel);
    let GitResponse::Head { branch, upstream } = run(GitRequest::Head {}).unwrap() else {
        panic!("head response")
    };
    assert_eq!(branch.as_deref(), Some("main"));
    assert_eq!(upstream.as_deref(), Some("origin/main"));

    fs::write(peer.join("peer.txt"), "peer\n").unwrap();
    assert!(demo.git_at(&peer, ["add", "peer.txt"]).status.success());
    assert!(
        demo.git_at(&peer, ["commit", "-m", "peer"])
            .status
            .success()
    );
    assert!(
        demo.git_at(&peer, ["push", "origin", "main"])
            .status
            .success()
    );
    run(GitRequest::PullUpstream {}).unwrap();
    assert_eq!(
        fs::read_to_string(demo.repo.join("peer.txt")).unwrap(),
        "peer\n"
    );

    fs::write(demo.repo.join("local.txt"), "local\n").unwrap();
    demo.ok(["add", "local.txt"]);
    demo.ok(["commit", "-m", "local"]);
    run(GitRequest::PushUpstream {}).unwrap();
    let remote_main = |demo: &DemoGit| {
        String::from_utf8_lossy(
            &demo
                .git_at(&demo.remote, ["rev-parse", "refs/heads/main"])
                .stdout,
        )
        .trim()
        .to_owned()
    };
    assert_eq!(remote_main(&demo), demo.ok(["rev-parse", "HEAD"]).trim());

    assert!(
        demo.git_at(&peer, ["pull", "--ff-only", "origin", "main"])
            .status
            .success()
    );
    fs::write(peer.join("peer.txt"), "peer advance\n").unwrap();
    assert!(
        demo.git_at(&peer, ["commit", "-am", "advance"])
            .status
            .success()
    );
    assert!(
        demo.git_at(&peer, ["push", "origin", "main"])
            .status
            .success()
    );
    let peer_head = remote_main(&demo);
    fs::write(demo.repo.join("local.txt"), "diverge\n").unwrap();
    demo.ok(["commit", "-am", "diverge"]);
    let error = run(GitRequest::PushUpstream {}).unwrap_err();
    assert_eq!(error.code, GitErrorCode::ToolFailed);
    assert!(
        error.message.starts_with("Push rejeitado"),
        "{}",
        error.message
    );
    assert_eq!(remote_main(&demo), peer_head);
}

#[test]
fn upstream_sync_explains_detached_head_and_missing_upstream() {
    let demo = DemoGit::new();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::new(None).unwrap();
    let cancel = AtomicBool::new(false);
    let run = |request| service.execute(&registry, "main", workspace.id(), request, &cancel);
    demo.ok(["switch", "-c", "solo"]);
    let GitResponse::Head { branch, upstream } = run(GitRequest::Head {}).unwrap() else {
        panic!("head response")
    };
    assert_eq!((branch.as_deref(), upstream), (Some("solo"), None));
    let error = run(GitRequest::PushUpstream {}).unwrap_err();
    assert_eq!(error.code, GitErrorCode::InvalidInput);
    assert!(
        error.message.contains("não tem upstream"),
        "{}",
        error.message
    );

    demo.ok(["switch", "--detach", "main"]);
    let GitResponse::Head { branch, upstream } = run(GitRequest::Head {}).unwrap() else {
        panic!("head response")
    };
    assert_eq!((branch, upstream), (None, None));
    let error = run(GitRequest::PullUpstream {}).unwrap_err();
    assert!(
        error.message.starts_with("HEAD destacado"),
        "{}",
        error.message
    );
}

#[test]
fn upstream_sync_refuses_repository_commands_credentials_and_transports() {
    let demo = DemoGit::new();
    let (registry, workspace) = trusted(&demo);
    let service = GitService::new(None).unwrap();
    let cancel = AtomicBool::new(false);
    let run = |request| service.execute(&registry, "main", workspace.id(), request, &cancel);
    for (key, value) in [
        ("core.sshCommand", "ssh -o ProxyCommand=false"),
        ("core.askPass", "/bin/true"),
        ("credential.helper", "store"),
        ("http.proxy", "http://127.0.0.1:9"),
        ("url.file:///tmp/other.insteadOf", "origin-alias"),
        ("remote.origin.uploadpack", "/bin/true"),
        ("remote.origin.receivepack", "/bin/true"),
    ] {
        demo.ok(["config", key, value]);
        let error = run(GitRequest::PullUpstream {}).unwrap_err();
        assert_eq!(error.code, GitErrorCode::InvalidInput, "{key}");
        assert!(
            error.message.contains(&key.to_ascii_lowercase()),
            "{key}: {}",
            error.message
        );
        demo.ok(["config", "--unset", key]);
    }

    let marker = demo.root.join("ext-ran");
    demo.ok([
        "remote",
        "set-url",
        "origin",
        &format!("ext::sh -c touch% {}", marker.display()),
    ]);
    let error = run(GitRequest::PullUpstream {}).unwrap_err();
    assert_eq!(error.code, GitErrorCode::ToolFailed);
    assert!(
        error.message.contains("transporte não permitido"),
        "{}",
        error.message
    );
    assert!(!marker.exists());
}
