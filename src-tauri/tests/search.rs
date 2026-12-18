#![cfg(target_os = "linux")]

use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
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
}

impl Drop for DemoSearch {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            eprintln!("could not remove disposable search fixture: {error}");
        }
    }
}

#[test]
fn cancelling_a_running_process_reaps_its_child_group() {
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
    let mut command = Command::new("/usr/bin/cat");
    command
        .arg("stream.pipe")
        .current_dir(&demo.0)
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
    SearchService::new()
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
            error: Some(SearchError::InvalidInput),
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
    git(&["symbolic-ref", "HEAD", "refs/heads/other"]);
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut moved = false;
    while Instant::now() < deadline && !moved {
        moved = service.read_output("main", workspace.id(), id).unwrap().iter().any(|event| matches!(&event.payload, StreamPayload::ExternalChange { path } if path == ".git/HEAD"));
        thread::sleep(Duration::from_millis(10));
    }
    assert!(moved);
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
fn service_skips_hidden_binary_non_utf8_and_every_ignore_source() {
    let demo = DemoSearch::new();
    let files: [(&str, &[u8]); 8] = [
        ("src/found.php", b"needle a.b\n"),
        ("src/axb.php", b"needle axb\n"),
        ("src/.hidden.php", b"needle\n"),
        (".config/hidden.php", b"needle\n"),
        ("src/binary.php", b"needle\0\n"),
        ("src/latin.php", b"needle \xe9\n"),
        ("src/skipped.php", b"needle\n"),
        ("src/excluded.php", b"needle\n"),
    ];
    for (path, bytes) in files {
        fs::create_dir_all(demo.0.join(path).parent().unwrap()).unwrap();
        fs::write(demo.0.join(path), bytes).unwrap();
    }
    fs::write(demo.0.join(".ignore"), "skipped.php\n").unwrap();
    fs::create_dir_all(demo.0.join(".git/info")).unwrap();
    fs::write(demo.0.join(".git/info/exclude"), "excluded.php\n").unwrap();
    let (workspaces, workspace) = open_demo(&demo);
    let service = service();
    let mut literal = query("needle a.b");
    literal.regex = false;
    for (search, expected) in [
        (query("needle"), vec!["src/axb.php", "src/found.php"]),
        (literal, vec!["src/found.php"]),
    ] {
        let id = service
            .start(&workspaces, "main", workspace.id(), search)
            .unwrap();
        let mut paths: Vec<_> = collect(&service, workspace.id(), id)
            .into_iter()
            .filter_map(|event| match event {
                StreamPayload::Match { result } => Some(result.path),
                _ => None,
            })
            .collect();
        paths.sort();
        assert_eq!(paths, expected);
        service.close("main", workspace.id(), id).unwrap();
    }
}

/// Timing for the evidence: `ARP_SEARCH_BENCH=/some/project cargo test --test search -- --ignored --nocapture`.
#[test]
#[ignore = "measures a real folder named by ARP_SEARCH_BENCH"]
fn measure_search_on_a_real_project() {
    let root = PathBuf::from(std::env::var("ARP_SEARCH_BENCH").expect("ARP_SEARCH_BENCH"));
    let workspaces = WorkspaceRegistry::new().unwrap();
    let target = WorkspaceTarget {
        php_target: "8.2".into(),
        laravel_major: None,
    };
    let workspace = workspaces.open("main", root, target).unwrap();
    let service = service();
    for (label, pattern) in [("literal", "function"), ("regex", r"fn \w+\(")]
        .into_iter()
        .cycle()
        .take(4)
    {
        let search = SearchQuery {
            pattern: pattern.into(),
            regex: label == "regex",
            extensions: Vec::new(),
            excludes: Vec::new(),
        };
        let started = Instant::now();
        let id = service
            .start(&workspaces, "main", workspace.id(), search)
            .unwrap();
        let events = collect(&service, workspace.id(), id);
        let matches = events
            .iter()
            .filter(|event| matches!(event, StreamPayload::Match { .. }))
            .count();
        println!(
            "{label} {pattern:?}: {matches} resultados em {} ms; fim: {:?}",
            started.elapsed().as_millis(),
            events.last()
        );
        service.close("main", workspace.id(), id).unwrap();
    }
}
