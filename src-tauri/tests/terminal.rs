#![cfg(target_os = "linux")]

use std::{
    fs,
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};

use arp_poc::{
    core::workspace::{WorkspaceRegistry, WorkspaceTarget, WorkspaceTrust},
    services::terminal::{TerminalError, TerminalOutput, TerminalService},
};
use uuid::Uuid;

struct DemoWorkspace(PathBuf);

impl DemoWorkspace {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("arp-terminal-{}", Uuid::new_v4()));
        fs::create_dir(&path).expect("create disposable workspace");
        Self(path)
    }

    fn open(
        &self,
        registry: &WorkspaceRegistry,
        window: &str,
    ) -> arp_poc::core::workspace::Workspace {
        registry
            .open(
                window,
                self.0.clone(),
                WorkspaceTarget {
                    php_target: "7.0".into(),
                    laravel_major: None,
                },
            )
            .unwrap()
    }
}

impl Drop for DemoWorkspace {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            eprintln!("could not remove disposable terminal workspace: {error}");
        }
    }
}

fn open_shell(
    terminals: &TerminalService,
    workspaces: &WorkspaceRegistry,
    workspace: &arp_poc::core::workspace::Workspace,
    window: &str,
) -> arp_poc::services::terminal::TerminalInfo {
    terminals
        .open(
            workspaces,
            window,
            workspace.id(),
            PathBuf::from("/bin/sh").as_path(),
            24,
            80,
        )
        .unwrap()
}

#[test]
fn terminal_requires_trusted_workspace_and_isolates_session_ownership() {
    let project = DemoWorkspace::new();
    let workspaces = WorkspaceRegistry::new().unwrap();
    let owner = project.open(&workspaces, "main");
    let other = project.open(&workspaces, "comparison");
    let terminals = TerminalService::new();

    assert_eq!(
        terminals.open(
            &workspaces,
            "main",
            owner.id(),
            PathBuf::from("/bin/sh").as_path(),
            24,
            80
        ),
        Err(TerminalError::Untrusted)
    );
    workspaces
        .set_trust("main", owner.id(), WorkspaceTrust::Trusted)
        .unwrap();
    workspaces
        .set_trust("comparison", other.id(), WorkspaceTrust::Trusted)
        .unwrap();
    let session = open_shell(&terminals, &workspaces, &owner, "main");
    assert_eq!(
        terminals.write("comparison", other.id(), session.id, b"echo no\n"),
        Err(TerminalError::Unauthorized)
    );
    assert_eq!(
        terminals.resize("main", owner.id(), session.id, 0, 80),
        Err(TerminalError::InvalidInput)
    );
    assert_eq!(
        terminals.write("main", owner.id(), session.id, &[]),
        Err(TerminalError::InvalidInput)
    );
    assert_eq!(
        terminals.write("main", owner.id(), session.id, &vec![b'x'; 65537]),
        Err(TerminalError::LimitExceeded)
    );
    assert_eq!(
        terminals.read_output("comparison", other.id(), session.id),
        Err(TerminalError::Unauthorized)
    );
    assert_eq!(
        terminals
            .next_output("comparison", owner.id(), session.id)
            .unwrap_err(),
        TerminalError::Unauthorized
    );
    assert_eq!(
        terminals
            .next_output("main", other.id(), session.id)
            .unwrap_err(),
        TerminalError::Unauthorized
    );
    assert_eq!(
        terminals.close("comparison", other.id(), session.id),
        Err(TerminalError::Unauthorized)
    );
    terminals.close("main", owner.id(), session.id).unwrap();
}

#[test]
fn workspace_teardown_can_overlap_a_tab_close() {
    let project = DemoWorkspace::new();
    let workspaces = WorkspaceRegistry::new().unwrap();
    let owner = project.open(&workspaces, "main");
    workspaces
        .set_trust("main", owner.id(), WorkspaceTrust::Trusted)
        .unwrap();
    let terminals = TerminalService::new();
    let first = open_shell(&terminals, &workspaces, &owner, "main");
    let second = open_shell(&terminals, &workspaces, &owner, "main");
    thread::scope(|scope| {
        let close_tab = scope.spawn(|| terminals.close("main", owner.id(), second.id));
        terminals.close_workspace("main", owner.id()).unwrap();
        // If workspace shutdown won, the individual ID is no longer registered.
        assert!(matches!(
            close_tab.join().unwrap(),
            Ok(()) | Err(TerminalError::Unauthorized)
        ));
    });
    for tab in [first, second] {
        assert_eq!(
            terminals
                .next_output("main", owner.id(), tab.id)
                .unwrap_err(),
            TerminalError::Unauthorized
        );
        assert_eq!(
            terminals.read_output("main", owner.id(), tab.id),
            Err(TerminalError::Unauthorized)
        );
    }
}

#[test]
fn close_waits_for_frame_delivery_in_progress() {
    use std::sync::mpsc;
    let project = DemoWorkspace::new();
    let workspaces = WorkspaceRegistry::new().unwrap();
    let workspace = project.open(&workspaces, "main");
    let wid = workspace.id();
    workspaces
        .set_trust("main", wid, WorkspaceTrust::Trusted)
        .unwrap();
    let terminals = TerminalService::new();
    let id = open_shell(&terminals, &workspaces, &workspace, "main").id;
    terminals.write("main", wid, id, b"echo frame\n").unwrap();

    thread::scope(|scope| {
        let (entered, receiving) = mpsc::channel();
        let (release, resume) = mpsc::channel();
        let service = &terminals;
        let pull = scope.spawn(move || {
            service
                .deliver_output("main", wid, id, |_| {
                    entered.send(()).unwrap();
                    resume.recv_timeout(Duration::from_secs(5)).unwrap();
                })
                .unwrap()
                .unwrap();
        });
        receiving.recv_timeout(Duration::from_secs(5)).unwrap();
        let close = scope.spawn(|| terminals.close("main", wid, id));
        let deadline = Instant::now() + Duration::from_secs(3);
        while terminals.resize("main", wid, id, 24, 80).is_ok() {
            assert!(Instant::now() < deadline);
            thread::yield_now();
        }
        assert!(!close.is_finished());
        release.send(()).unwrap();
        pull.join().unwrap();
        close.join().unwrap().unwrap();
    });
    assert_eq!(
        terminals.next_output("main", wid, id).unwrap_err(),
        TerminalError::Unauthorized
    );
}

#[test]
fn terminal_round_trips_input_output_resizes_and_closes_its_process_group() {
    let project = DemoWorkspace::new();
    let workspaces = WorkspaceRegistry::new().unwrap();
    let workspace = project.open(&workspaces, "main");
    workspaces
        .set_trust("main", workspace.id(), WorkspaceTrust::Trusted)
        .unwrap();
    let terminals = TerminalService::new();
    let session = open_shell(&terminals, &workspaces, &workspace, "main");

    terminals
        .resize("main", workspace.id(), session.id, 33, 101)
        .unwrap();
    terminals
        .write(
            "main",
            workspace.id(),
            session.id,
            b"printf 'terminal:%s\\n' ready; pwd; stty size\n",
        )
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut output = Vec::new();
    while Instant::now() < deadline {
        for event in terminals
            .read_output("main", workspace.id(), session.id)
            .unwrap()
        {
            if let TerminalOutput::Data(bytes) = event {
                output.extend(bytes);
            }
        }
        if String::from_utf8_lossy(&output).contains("33 101") {
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    let output = String::from_utf8_lossy(&output);
    assert!(output.contains("terminal:ready\r\n"));
    assert!(output.contains(project.0.to_str().unwrap()));
    assert!(output.contains("33 101\r\n"));
    terminals.close_workspace("main", workspace.id()).unwrap();
    assert_eq!(
        terminals.write("main", workspace.id(), session.id, b"echo closed\n"),
        Err(TerminalError::Unauthorized)
    );
}

#[test]
fn output_larger_than_queue_is_delivered_without_truncation() {
    let project = DemoWorkspace::new();
    let workspaces = WorkspaceRegistry::new().unwrap();
    let workspace = project.open(&workspaces, "main");
    workspaces
        .set_trust("main", workspace.id(), WorkspaceTrust::Trusted)
        .unwrap();
    let terminals = TerminalService::new();
    let session = open_shell(&terminals, &workspaces, &workspace, "main");
    terminals
        .write(
            "main",
            workspace.id(),
            session.id,
            b"printf '\\036'; head -c 6291456 /dev/zero | tr '\\000' x; printf '\\037'\n",
        )
        .unwrap();
    // Let the bounded queue apply backpressure before consuming output.
    thread::sleep(Duration::from_millis(200));
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut output = Vec::new();
    while Instant::now() < deadline && !output.contains(&0x1f) {
        for event in terminals
            .read_output("main", workspace.id(), session.id)
            .unwrap()
        {
            match event {
                TerminalOutput::Data(bytes) => output.extend(bytes),
                TerminalOutput::Failed => panic!("PTY output failed"),
                _ => {}
            }
        }
        thread::sleep(Duration::from_millis(5));
    }
    terminals.close("main", workspace.id(), session.id).unwrap();
    let start = output
        .iter()
        .position(|byte| *byte == 0x1e)
        .expect("start marker")
        + 1;
    let end = output
        .iter()
        .position(|byte| *byte == 0x1f)
        .expect("end marker");
    assert_eq!(end - start, 6 * 1024 * 1024);
    assert!(output[start..end].iter().all(|byte| *byte == b'x'));
}

#[test]
fn saturated_output_queue_can_be_closed_without_a_consumer() {
    let project = DemoWorkspace::new();
    let workspaces = WorkspaceRegistry::new().unwrap();
    let workspace = project.open(&workspaces, "main");
    workspaces
        .set_trust("main", workspace.id(), WorkspaceTrust::Trusted)
        .unwrap();
    let terminals = TerminalService::new();
    let session = open_shell(&terminals, &workspaces, &workspace, "main");
    terminals
        .write("main", workspace.id(), session.id, b"yes\n")
        .unwrap();
    thread::sleep(Duration::from_millis(300));
    let started = Instant::now();
    terminals.close("main", workspace.id(), session.id).unwrap();
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn closing_terminal_terminates_a_background_job_in_its_own_process_group() {
    let project = DemoWorkspace::new();
    let workspaces = WorkspaceRegistry::new().unwrap();
    let workspace = project.open(&workspaces, "main");
    workspaces
        .set_trust("main", workspace.id(), WorkspaceTrust::Trusted)
        .unwrap();
    let terminals = TerminalService::new();
    let session = open_shell(&terminals, &workspaces, &workspace, "main");
    let pid_file = project.0.join("background.pid");
    terminals
        .write(
            "main",
            workspace.id(),
            session.id,
            b"sleep 30 & echo $! > background.pid\n",
        )
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    while !pid_file.exists() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(20));
    }
    let pid: u32 = fs::read_to_string(&pid_file)
        .expect("background child reports its PID")
        .trim()
        .parse()
        .expect("valid child PID");

    terminals.close("main", workspace.id(), session.id).unwrap();
    let proc_stat = PathBuf::from(format!("/proc/{pid}/stat"));
    let cleanup_deadline = Instant::now() + Duration::from_secs(2);
    while proc_stat.exists() && Instant::now() < cleanup_deadline {
        thread::sleep(Duration::from_millis(20));
    }
    assert!(
        !proc_stat.exists(),
        "terminal close left its background child process behind"
    );
}

#[test]
fn pull_output_has_session_identity_and_monotonic_sequences() {
    let project = DemoWorkspace::new();
    let workspaces = WorkspaceRegistry::new().unwrap();
    let workspace = project.open(&workspaces, "main");
    workspaces
        .set_trust("main", workspace.id(), WorkspaceTrust::Trusted)
        .unwrap();
    let terminals = TerminalService::new();
    let session = open_shell(&terminals, &workspaces, &workspace, "main");
    terminals
        .write(
            "main",
            workspace.id(),
            session.id,
            b"printf 'pull:%s\\n' ready\n",
        )
        .unwrap();
    let mut sequence = 0;
    let mut output = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        if let Some(frame) = terminals
            .next_output("main", workspace.id(), session.id)
            .unwrap()
        {
            assert_eq!(frame.id, session.id);
            assert_eq!(frame.sequence, sequence);
            sequence += 1;
            if let TerminalOutput::Data(bytes) = frame.event {
                output.extend(bytes);
            }
            if String::from_utf8_lossy(&output).contains("pull:ready\r\n") {
                break;
            }
        }
    }
    assert!(String::from_utf8_lossy(&output).contains("pull:ready\r\n"));
    terminals.close("main", workspace.id(), session.id).unwrap();
}

#[test]
fn shell_cwd_stays_on_the_pinned_directory_after_root_path_replacement() {
    let project = DemoWorkspace::new();
    let workspaces = WorkspaceRegistry::new().unwrap();
    let workspace = project.open(&workspaces, "main");
    workspaces
        .set_trust("main", workspace.id(), WorkspaceTrust::Trusted)
        .unwrap();
    fs::write(project.0.join("marker"), "original-cwd\n").unwrap();
    let renamed = project.0.with_extension("renamed");
    fs::rename(&project.0, &renamed).unwrap();
    fs::create_dir(&project.0).unwrap();
    fs::write(project.0.join("marker"), "replacement-cwd\n").unwrap();
    let terminals = TerminalService::new();
    let session = open_shell(&terminals, &workspaces, &workspace, "main");
    terminals
        .write("main", workspace.id(), session.id, b"cat marker\n")
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut output = Vec::new();
    while Instant::now() < deadline && !String::from_utf8_lossy(&output).contains("original-cwd") {
        if let Some(frame) = terminals
            .next_output("main", workspace.id(), session.id)
            .unwrap()
            && let TerminalOutput::Data(bytes) = frame.event
        {
            output.extend(bytes);
        }
    }
    terminals.close("main", workspace.id(), session.id).unwrap();
    fs::remove_dir_all(renamed).unwrap();
    assert!(String::from_utf8_lossy(&output).contains("original-cwd"));
    assert!(!String::from_utf8_lossy(&output).contains("replacement-cwd"));
}

#[test]
fn invalid_shell_candidates_do_not_start_a_session() {
    let project = DemoWorkspace::new();
    let workspaces = WorkspaceRegistry::new().unwrap();
    let workspace = project.open(&workspaces, "main");
    workspaces
        .set_trust("main", workspace.id(), WorkspaceTrust::Trusted)
        .unwrap();
    let terminals = TerminalService::new();
    let plain = project.0.join("shell");
    fs::write(&plain, b"").unwrap();
    for path in [
        PathBuf::from("sh"),
        project.0.clone(),
        plain,
        PathBuf::from("/bin/sh -c"),
    ] {
        assert!(matches!(
            terminals.open(&workspaces, "main", workspace.id(), &path, 24, 80),
            Err(TerminalError::InvalidInput | TerminalError::ProcessUnavailable)
        ));
    }
}

#[test]
fn folder_changes_are_private_ordered_and_independent_of_output() {
    let project = DemoWorkspace::new();
    fs::create_dir(project.0.join("src")).unwrap();
    let workspaces = WorkspaceRegistry::new().unwrap();
    let workspace = project.open(&workspaces, "main");
    workspaces
        .set_trust("main", workspace.id(), WorkspaceTrust::Trusted)
        .unwrap();
    let terminals = TerminalService::new();
    let session = open_shell(&terminals, &workspaces, &workspace, "main");
    let initial = serde_json::to_value(&session).unwrap();
    assert_eq!(
        initial["folder"],
        project.0.file_name().unwrap().to_str().unwrap()
    );
    assert!(!initial.to_string().contains('/'));

    let mut sequence = 0;
    for (command, expected) in [
        (
            "cd src; for i in $(seq 25); do printf 'abc'; sleep 0.03; done\n",
            "src",
        ),
        ("cd ..\n", project.0.file_name().unwrap().to_str().unwrap()),
    ] {
        terminals
            .write("main", workspace.id(), session.id, command.as_bytes())
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(4);
        loop {
            assert!(Instant::now() < deadline, "missing folder {expected}");
            let Some(frame) = terminals
                .next_output("main", workspace.id(), session.id)
                .unwrap()
            else {
                continue;
            };
            assert_eq!(frame.id, session.id);
            assert_eq!(frame.sequence, sequence);
            sequence += 1;
            let serialized = serde_json::to_value(&frame).unwrap();
            if !serialized["folder"].is_null() {
                assert_eq!(serialized["folder"], expected);
                break;
            }
        }
    }
    terminals.close("main", workspace.id(), session.id).unwrap();
}
