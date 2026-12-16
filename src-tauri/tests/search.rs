#![cfg(target_os = "linux")]

use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::PathBuf,
    process::{Command, Output, Stdio},
    thread,
    time::Duration,
};

use arp_poc::core::{
    operation::{OperationKind, OperationRegistry, OperationState},
    workspace::{WorkspaceRegistry, WorkspaceTarget},
};
use rustix::fs::{Mode, mkfifoat};
use uuid::Uuid;

struct DemoSearch(PathBuf);

impl DemoSearch {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("arp-search-{}", Uuid::new_v4()));
        fs::create_dir_all(root.join("src")).expect("create search fixture");
        fs::create_dir_all(root.join("vendor/lib")).expect("create ignored subtree");
        fs::write(root.join(".gitignore"), "vendor/\n").unwrap();
        fs::write(root.join("src/post.php"), "<?php $post->published();\n").unwrap();
        fs::write(
            root.join("src/generated.php"),
            "<?php $post->publishing();\n",
        )
        .unwrap();
        fs::write(
            root.join("vendor/lib/ignored.php"),
            "<?php $post->published();\n",
        )
        .unwrap();
        let output = Command::new("git")
            .args(["init", "--quiet", "--initial-branch=main"])
            .current_dir(&root)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .expect("initialize disposable search fixture");
        assert!(output.status.success());
        Self(root)
    }

    fn rg<const N: usize>(&self, args: [&str; N]) -> Output {
        Command::new("rg")
            .args(args)
            .arg(self.0.as_os_str())
            .env("RIPGREP_CONFIG_PATH", "/dev/null")
            .output()
            .expect("run ripgrep with explicit argv")
    }

    fn matches<const N: usize>(&self, args: [&str; N]) -> Vec<String> {
        let output = self.rg(args);
        assert!(
            output.status.success(),
            "ripgrep failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(str::to_owned)
            .collect()
    }
}

impl Drop for DemoSearch {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            eprintln!("could not remove disposable search fixture: {error}");
        }
    }
}

#[test]
fn regex_search_respects_gitignore_and_explicit_glob_exclusions() {
    let demo = DemoSearch::new();
    let results = demo.matches([
        "--files-with-matches",
        "--regexp",
        "publish(ed|ing)",
        "--glob",
        "*.php",
        "--glob",
        "!**/generated.php",
    ]);

    assert_eq!(results.len(), 1, "unexpected search matches: {results:?}");
    assert!(results[0].ends_with("src/post.php"));
    assert!(results.iter().all(|path| !path.contains("vendor")));
    assert!(results.iter().all(|path| !path.ends_with("generated.php")));
}

#[test]
fn a_second_search_observes_external_file_changes_without_reusing_old_results() {
    let demo = DemoSearch::new();
    let before = demo.matches(["--files-with-matches", "published"]);
    assert_eq!(before.len(), 1);
    assert!(before[0].ends_with("src/post.php"));

    fs::write(demo.0.join("src/post.php"), "<?php $post->archived();\n").unwrap();
    let after = demo.rg(["--files-with-matches", "published"]);
    assert_eq!(
        after.status.code(),
        Some(1),
        "no matches is not a search error"
    );
    assert!(after.stdout.is_empty());
    assert_eq!(demo.matches(["--files-with-matches", "archived"]).len(), 1);
}

#[test]
fn cancelling_a_running_search_reaps_its_child_group() {
    let demo = DemoSearch::new();
    let workspaces = WorkspaceRegistry::new().unwrap();
    let workspace = workspaces
        .open(
            "main",
            demo.0.clone(),
            WorkspaceTarget {
                php_target: "7.0".to_owned(),
                laravel_major: None,
            },
        )
        .unwrap();
    let fifo = demo.0.join("stream.pipe");
    let root = File::open(&demo.0).expect("open fixture directory");
    mkfifoat(&root, "stream.pipe", Mode::RWXU).expect("create controlled FIFO input");

    let operations = OperationRegistry::new();
    let mut command = Command::new("rg");
    command
        .args(["--text", "--json", "needle", "stream.pipe"])
        .current_dir(&demo.0)
        .env("RIPGREP_CONFIG_PATH", "/dev/null")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let operation = operations
        .spawn_process(
            &workspaces,
            "main",
            workspace.id(),
            OperationKind::Persistent,
            &mut command,
        )
        .expect("start search against controlled stream");

    let writer = thread::spawn(move || {
        let mut stream = OpenOptions::new()
            .write(true)
            .open(fifo)
            .expect("open FIFO writer");
        let block = b"needle\n".repeat(1024);
        loop {
            if stream.write_all(&block).is_err() {
                break;
            }
        }
    });
    thread::sleep(Duration::from_millis(50));
    assert_eq!(
        operations
            .cancel("main", workspace.id(), operation.id)
            .unwrap()
            .state,
        OperationState::Cancelled
    );
    writer.join().expect("finish the controlled FIFO writer");
    workspaces.close("main", workspace.id()).unwrap();
    assert!(workspaces.get("main", workspace.id()).is_err());
}

use arp_poc::services::search::{EndStatus, SearchQuery, SearchService, StreamPayload};
use std::time::Instant;

fn service() -> SearchService {
    let executable = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|path| path.join("rg"))
        .find(|path| path.is_file())
        .expect("configured rg");
    SearchService::new(executable).unwrap()
}
fn open_demo(demo: &DemoSearch) -> (WorkspaceRegistry, arp_poc::core::workspace::Workspace) {
    let workspaces = WorkspaceRegistry::new().unwrap();
    let workspace = workspaces
        .open(
            "main",
            demo.0.clone(),
            WorkspaceTarget {
                php_target: "7.0".into(),
                laravel_major: None,
            },
        )
        .unwrap();
    (workspaces, workspace)
}
fn query(pattern: &str) -> SearchQuery {
    SearchQuery {
        pattern: pattern.into(),
        regex: true,
        extensions: vec!["php".into()],
        excludes: vec!["**/generated.php".into()],
    }
}
fn collect(
    service: &SearchService,
    workspace: arp_poc::core::workspace::WorkspaceId,
    id: arp_poc::services::search::SearchId,
) -> Vec<StreamPayload> {
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut events = Vec::new();
    while Instant::now() < deadline {
        for event in service.read_output("main", workspace, id).unwrap() {
            let done = matches!(event.payload, StreamPayload::Finished { .. });
            events.push(event.payload);
            if done {
                return events;
            }
        }
        thread::sleep(Duration::from_millis(10));
    }
    panic!("stream did not finish");
}

#[test]
fn service_searches_incrementally_with_filters_and_refreshes_after_change() {
    let demo = DemoSearch::new();
    let (workspaces, workspace) = open_demo(&demo);
    let service = service();
    let id = service
        .start(
            &workspaces,
            "main",
            workspace.id(),
            query("publish(ed|ing)"),
        )
        .unwrap();
    let events = collect(&service, workspace.id(), id);
    let matches: Vec<_> = events
        .iter()
        .filter_map(|event| {
            if let StreamPayload::Match { result } = event {
                Some(result)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].path, "src/post.php");
    assert_eq!(matches[0].line, 1);
    assert!(matches!(
        events.last(),
        Some(StreamPayload::Finished {
            status: EndStatus::Succeeded,
            ..
        })
    ));
    service.close("main", workspace.id(), id).unwrap();
    fs::write(demo.0.join("src/post.php"), "<?php archived();\n").unwrap();
    let id = service
        .start(&workspaces, "main", workspace.id(), query("published"))
        .unwrap();
    let events = collect(&service, workspace.id(), id);
    assert_eq!(events.len(), 1);
    assert!(matches!(
        events[0],
        StreamPayload::Finished {
            status: EndStatus::Succeeded,
            ..
        }
    ));
    service.close("main", workspace.id(), id).unwrap();
}

#[test]
fn watcher_signals_atomic_replacement_without_changing_revision_or_buffer() {
    let demo = DemoSearch::new();
    let (workspaces, workspace) = open_demo(&demo);
    let service = service();
    let original = arp_poc::services::filesystem::read_file(
        &workspaces,
        "main",
        workspace.id(),
        "src/post.php",
    )
    .unwrap();
    let id = service
        .watch(
            &workspaces,
            "main",
            workspace.id(),
            vec!["src/post.php".into()],
        )
        .unwrap();
    fs::write(demo.0.join("src/replacement.php"), "external edit\n").unwrap();
    fs::rename(
        demo.0.join("src/replacement.php"),
        demo.0.join("src/post.php"),
    )
    .unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut seen = false;
    while Instant::now() < deadline && !seen {
        seen = service.read_output("main", workspace.id(), id).unwrap().iter().any(|event| matches!(&event.payload, StreamPayload::ExternalChange { path } if path == "src/post.php"));
        thread::sleep(Duration::from_millis(10));
    }
    assert!(seen, "watcher detects atomic replacement");
    assert!(matches!(
        arp_poc::services::filesystem::save_file(
            &workspaces,
            "main",
            workspace.id(),
            &original.revision,
            original.eol,
            "unsaved buffer\n"
        ),
        Err(arp_poc::services::filesystem::FileError::Conflict)
    ));
    assert_eq!(
        fs::read_to_string(demo.0.join("src/post.php")).unwrap(),
        "external edit\n"
    );
    service.close("main", workspace.id(), id).unwrap();
}

#[test]
fn service_isolates_ids_rejects_traversal_and_cancels_a_saturated_queue() {
    use arp_poc::services::search::SearchError;
    let demo = DemoSearch::new();
    let (workspaces, workspace) = open_demo(&demo);
    let service = service();
    fs::write(demo.0.join("src/many.php"), "needle\n".repeat(20000)).unwrap();
    let id = service
        .start(&workspaces, "main", workspace.id(), query("needle"))
        .unwrap();
    assert_eq!(
        service
            .read_output("other", workspace.id(), id)
            .unwrap_err(),
        SearchError::Unauthorized
    );
    assert_eq!(
        service.cancel("other", workspace.id(), id),
        Err(SearchError::Unauthorized)
    );
    assert_eq!(
        service
            .watch(
                &workspaces,
                "main",
                workspace.id(),
                vec!["../outside.php".into()]
            )
            .unwrap_err(),
        SearchError::InvalidInput
    );
    thread::sleep(Duration::from_millis(150));
    service.cancel("main", workspace.id(), id).unwrap();
    service.cancel("main", workspace.id(), id).unwrap();
    let events = collect(&service, workspace.id(), id);
    assert!(matches!(
        events.last(),
        Some(StreamPayload::Finished {
            status: EndStatus::Cancelled,
            ..
        })
    ));
    assert!(
        service
            .read_output("main", workspace.id(), id)
            .unwrap()
            .is_empty(),
        "end is sent only once"
    );
    service.close("main", workspace.id(), id).unwrap();
}

#[test]
fn invalid_regex_and_match_limit_fail_explicitly() {
    use arp_poc::services::search::SearchError;
    let demo = DemoSearch::new();
    let (workspaces, workspace) = open_demo(&demo);
    let service = service();
    let mut invalid = query("[");
    invalid.extensions = vec!["nonexistent".into()];
    let id = service
        .start(&workspaces, "main", workspace.id(), invalid)
        .unwrap();
    let events = collect(&service, workspace.id(), id);
    assert!(matches!(
        events.last(),
        Some(StreamPayload::Finished {
            status: EndStatus::Failed,
            error: Some(SearchError::ToolFailed),
            diagnostic: Some(_),
            ..
        })
    ));
    service.close("main", workspace.id(), id).unwrap();
    fs::write(demo.0.join("src/many.php"), "needle\n".repeat(10001)).unwrap();
    let id = service
        .start(&workspaces, "main", workspace.id(), query("needle"))
        .unwrap();
    let events = collect(&service, workspace.id(), id);
    assert!(matches!(
        events.last(),
        Some(StreamPayload::Finished {
            status: EndStatus::Failed,
            error: Some(SearchError::LimitExceeded),
            count: 10000,
            ..
        })
    ));
    service.close("main", workspace.id(), id).unwrap();
}

#[test]
fn service_does_not_follow_symlinks_and_keeps_the_original_root() {
    let demo = DemoSearch::new();
    let external = DemoSearch::new();
    fs::write(external.0.join("secret.php"), "external-sentinel\n").unwrap();
    std::os::unix::fs::symlink(external.0.join("secret.php"), demo.0.join("src/link.php")).unwrap();
    let (workspaces, workspace) = open_demo(&demo);
    let service = service();
    let id = service
        .start(
            &workspaces,
            "main",
            workspace.id(),
            query("external-sentinel"),
        )
        .unwrap();
    let events = collect(&service, workspace.id(), id);
    assert!(matches!(
        events.as_slice(),
        [StreamPayload::Finished {
            status: EndStatus::Succeeded,
            count: 0,
            ..
        }]
    ));
    service.close("main", workspace.id(), id).unwrap();
    let renamed = demo.0.with_extension("renamed");
    fs::rename(&demo.0, &renamed).unwrap();
    fs::create_dir(&demo.0).unwrap();
    fs::write(demo.0.join("replacement.php"), "published replacement\n").unwrap();
    let id = service
        .start(&workspaces, "main", workspace.id(), query("published"))
        .unwrap();
    let events = collect(&service, workspace.id(), id);
    assert!(events.iter().any(
        |event| matches!(event, StreamPayload::Match { result } if result.path == "src/post.php")
    ));
    assert!(!events.iter().any(
        |event| matches!(event, StreamPayload::Match { result } if result.path == "replacement.php")
    ));
    service.close("main", workspace.id(), id).unwrap();
    fs::remove_dir_all(renamed).unwrap();
    assert_eq!(
        fs::read_to_string(external.0.join("secret.php")).unwrap(),
        "external-sentinel\n"
    );
}

#[test]
fn stream_sequences_end_after_all_matches_and_workspace_close_revokes_ids() {
    let demo = DemoSearch::new();
    let (workspaces, workspace) = open_demo(&demo);
    let service = service();
    fs::write(demo.0.join("src/sequence.php"), "sequence\n".repeat(150)).unwrap();
    let id = service
        .start(&workspaces, "main", workspace.id(), query("sequence"))
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut sequence = 0;
    let mut done = false;
    while !done && Instant::now() < deadline {
        for event in service.read_output("main", workspace.id(), id).unwrap() {
            assert_eq!(event.id, id);
            assert_eq!(event.sequence, sequence);
            sequence += 1;
            if matches!(event.payload, StreamPayload::Finished { .. }) {
                assert!(!done);
                done = true;
            }
        }
        thread::sleep(Duration::from_millis(1));
    }
    assert!(done);
    assert_eq!(sequence, 151);
    let watch = service
        .watch(
            &workspaces,
            "main",
            workspace.id(),
            vec!["src/post.php".into()],
        )
        .unwrap();
    service.close_workspace("main", workspace.id()).unwrap();
    assert!(service.read_output("main", workspace.id(), watch).is_err());
    assert!(service.read_output("main", workspace.id(), id).is_err());
}

#[test]
fn service_preserves_utf8_byte_ranges_and_surfaces_long_lines() {
    use arp_poc::services::search::SearchError;
    let demo = DemoSearch::new();
    let (workspaces, workspace) = open_demo(&demo);
    let service = service();
    fs::write(demo.0.join("src/unicode.php"), "é 😀 needle needle\n").unwrap();
    let id = service
        .start(&workspaces, "main", workspace.id(), query("needle"))
        .unwrap();
    let events = collect(&service, workspace.id(), id);
    let result = events
        .iter()
        .find_map(|event| {
            if let StreamPayload::Match { result } = event {
                Some(result)
            } else {
                None
            }
        })
        .unwrap();
    assert_eq!(result.text, "é 😀 needle needle\n");
    assert_eq!(result.ranges[0].start, 8);
    assert_eq!(result.ranges[0].end, 14);
    assert_eq!(result.ranges.len(), 2);
    service.close("main", workspace.id(), id).unwrap();
    fs::write(
        demo.0.join("src/long.php"),
        format!("needle{}\n", "x".repeat(65536)),
    )
    .unwrap();
    let id = service
        .start(&workspaces, "main", workspace.id(), query("needle"))
        .unwrap();
    let events = collect(&service, workspace.id(), id);
    assert!(matches!(
        events.last(),
        Some(StreamPayload::Finished {
            status: EndStatus::Failed,
            error: Some(SearchError::LimitExceeded),
            ..
        })
    ));
    service.close("main", workspace.id(), id).unwrap();
}

#[test]
fn ipc_pull_preserves_sequence_and_no_search_starts_during_teardown() {
    use arp_poc::services::search::SearchError;
    let demo = DemoSearch::new();
    let (workspaces, workspace) = open_demo(&demo);
    let service = service();
    let id = service
        .start(&workspaces, "main", workspace.id(), query("published"))
        .unwrap();
    let mut sequence = 0;
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut done = false;
    while !done && Instant::now() < deadline {
        if let Some(frame) = service.next_output("main", workspace.id(), id).unwrap() {
            assert_eq!(frame.sequence, sequence);
            sequence += 1;
            done = matches!(frame.payload, StreamPayload::Finished { .. });
        }
    }
    assert!(done);
    workspaces.begin_close("main", workspace.id()).unwrap();
    assert_eq!(
        service
            .start(&workspaces, "main", workspace.id(), query("published"))
            .unwrap_err(),
        SearchError::Unauthorized
    );
    assert_eq!(
        service
            .watch(
                &workspaces,
                "main",
                workspace.id(),
                vec!["src/post.php".into()]
            )
            .unwrap_err(),
        SearchError::Unauthorized
    );
    service.close_workspace("main", workspace.id()).unwrap();
    workspaces.close("main", workspace.id()).unwrap();
}

#[test]
fn fixed_index_watch_requires_trust_and_detects_staging_changes() {
    use arp_poc::core::workspace::WorkspaceTrust;
    use arp_poc::services::search::SearchError;
    let demo = DemoSearch::new();
    let (workspaces, workspace) = open_demo(&demo);
    let service = service();
    let git = |args: &[&str]| {
        assert!(
            Command::new("git")
                .args(args)
                .current_dir(&demo.0)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .status()
                .unwrap()
                .success()
        );
    };
    git(&["add", "src/post.php"]);
    assert_eq!(
        service
            .watch_git_index(&workspaces, "main", workspace.id())
            .unwrap_err(),
        SearchError::Unauthorized
    );
    workspaces
        .set_trust("main", workspace.id(), WorkspaceTrust::Trusted)
        .unwrap();
    let id = service
        .watch_git_index(&workspaces, "main", workspace.id())
        .unwrap();
    fs::write(demo.0.join("src/post.php"), "index changed\n").unwrap();
    git(&["add", "src/post.php"]);
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut changed = false;
    while Instant::now() < deadline && !changed {
        changed = service.read_output("main", workspace.id(), id).unwrap().iter().any(|event| matches!(&event.payload, StreamPayload::ExternalChange { path } if path == ".git/index"));
        thread::sleep(Duration::from_millis(10));
    }
    assert!(changed);
    service.close("main", workspace.id(), id).unwrap();
}

#[test]
fn file_name_search_respects_ignores_and_window_scope_in_an_untrusted_workspace() {
    use arp_poc::services::search::SearchError;
    let demo = DemoSearch::new();
    let outside = DemoSearch::new();
    let outside_file = outside.0.join("outside.php");
    fs::write(&outside_file, "outside").unwrap();
    std::os::unix::fs::symlink(&outside_file, demo.0.join("src/link.php")).unwrap();
    std::os::unix::fs::symlink(&outside.0, demo.0.join("outside")).unwrap();
    fs::write(demo.0.join(".git/concealed.php"), "git metadata").unwrap();
    fs::write(demo.0.join("src/Binary.php"), [0, 255]).unwrap();

    let (workspaces, workspace) = open_demo(&demo);
    let service = service();
    assert_eq!(
        service.find_files(&workspaces, "other", workspace.id(), "php".into()),
        Err(SearchError::Unauthorized)
    );
    assert_eq!(
        service.find_files(&workspaces, "main", workspace.id(), "é".repeat(129)),
        Err(SearchError::InvalidInput)
    );
    let id = service
        .find_files(&workspaces, "main", workspace.id(), "  .PHP  ".into())
        .unwrap();
    assert_eq!(
        service
            .read_output("other", workspace.id(), id)
            .unwrap_err(),
        SearchError::Unauthorized
    );
    let events = collect(&service, workspace.id(), id);
    let [
        StreamPayload::FileNames { paths, truncated },
        StreamPayload::Finished { status, count, .. },
    ] = events.as_slice()
    else {
        panic!("unexpected name result: {events:?}");
    };
    let mut paths = paths.to_owned();
    paths.sort();
    assert_eq!(
        paths,
        ["src/Binary.php", "src/generated.php", "src/post.php"]
    );
    assert!(!truncated);
    assert_eq!(*status, EndStatus::Succeeded);
    assert_eq!(*count, 3);
    service.close("main", workspace.id(), id).unwrap();
}

#[test]
fn file_name_search_reports_the_result_limit() {
    let demo = DemoSearch::new();
    for index in 0..201 {
        fs::write(demo.0.join(format!("src/name-{index:03}.txt")), "").unwrap();
    }
    let (workspaces, workspace) = open_demo(&demo);
    let service = service();
    let id = service
        .find_files(&workspaces, "main", workspace.id(), "name-".into())
        .unwrap();
    let events = collect(&service, workspace.id(), id);
    assert!(matches!(
        events.as_slice(),
        [
            StreamPayload::FileNames { paths, truncated: true },
            StreamPayload::Finished { status: EndStatus::Succeeded, count: 200, .. }
        ] if paths.len() == 200
    ));
    service.close("main", workspace.id(), id).unwrap();
}

#[test]
fn file_name_search_can_cancel_a_running_discovery() {
    use arp_poc::services::search::SearchError;
    use std::os::unix::fs::PermissionsExt;
    let demo = DemoSearch::new();
    let executable = demo.0.join("slow-discovery");
    fs::write(
        &executable,
        "#!/bin/sh\n: > discovery-started\nexec /usr/bin/sleep 30\n",
    )
    .unwrap();
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o700)).unwrap();
    let (workspaces, workspace) = open_demo(&demo);
    let service = SearchService::new(executable).unwrap();
    let id = service
        .find_files(&workspaces, "main", workspace.id(), "post".into())
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    let ready = demo.0.join("discovery-started");
    while !ready.exists() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
    }
    assert!(ready.exists(), "discovery did not start");
    assert_eq!(
        service.cancel("other", workspace.id(), id),
        Err(SearchError::Unauthorized)
    );
    service.cancel("main", workspace.id(), id).unwrap();
    assert!(matches!(
        collect(&service, workspace.id(), id).as_slice(),
        [StreamPayload::Finished {
            status: EndStatus::Cancelled,
            ..
        }]
    ));
    service.close_workspace("main", workspace.id()).unwrap();
    assert_eq!(
        service.read_output("main", workspace.id(), id).unwrap_err(),
        SearchError::Unauthorized
    );
}
