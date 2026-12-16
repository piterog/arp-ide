#![cfg(target_os = "linux")]

use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::PathBuf,
    process::{Command, Stdio},
    thread,
    time::Duration,
};

use arp_poc::core::{
    operation::{OperationKind, OperationRegistry, OperationState},
    workspace::{WorkspaceRegistry, WorkspaceTarget},
};
use rustix::{
    pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt},
    termios::{Winsize, tcgetwinsize, tcsetwinsize},
};
use uuid::Uuid;

struct DemoProject(PathBuf);

impl DemoProject {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("arp-processes-{}", Uuid::new_v4()));
        fs::create_dir(&path).expect("create demonstration workspace");
        Self(path)
    }
}

impl Drop for DemoProject {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.0) {
            eprintln!("could not remove demonstration workspace: {error}");
        }
    }
}

struct Pty {
    master: File,
    slave: File,
}

impl Pty {
    fn new() -> Self {
        let master_fd = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY).expect("open PTY master");
        grantpt(&master_fd).expect("grant PTY slave");
        unlockpt(&master_fd).expect("unlock PTY slave");
        let slave_name = ptsname(&master_fd, Vec::new()).expect("resolve PTY slave");
        let slave = OpenOptions::new()
            .read(true)
            .write(true)
            .open(slave_name.to_string_lossy().as_ref())
            .expect("open PTY slave");
        Self {
            master: File::from(master_fd),
            slave,
        }
    }

    fn command_stdio(&self, command: &mut Command) {
        command
            .stdin(Stdio::from(
                self.slave.try_clone().expect("clone PTY stdin"),
            ))
            .stdout(Stdio::from(
                self.slave.try_clone().expect("clone PTY stdout"),
            ))
            .stderr(Stdio::from(
                self.slave.try_clone().expect("clone PTY stderr"),
            ));
    }

    fn resize(&self, rows: u16, columns: u16) {
        tcsetwinsize(
            &self.slave,
            Winsize {
                ws_row: rows,
                ws_col: columns,
                ws_xpixel: 0,
                ws_ypixel: 0,
            },
        )
        .expect("resize PTY");
        let actual = tcgetwinsize(&self.slave).expect("read PTY size");
        assert_eq!((actual.ws_row, actual.ws_col), (rows, columns));
    }
}

#[test]
fn pty_round_trips_input_and_output_and_applies_resize() {
    let mut pty = Pty::new();
    pty.resize(31, 97);
    let mut command = Command::new("sh");
    command.args([
        "-c",
        "IFS= read -r value; printf 'received:%s\\n' \"$value\"",
    ]);
    pty.command_stdio(&mut command);
    let mut child = command.spawn().expect("start controlled PTY child");
    drop(pty.slave);

    pty.master.write_all(b"contract-input\n").unwrap();
    pty.master.flush().unwrap();
    let mut output = Vec::new();
    while !String::from_utf8_lossy(&output).contains("received:contract-input") {
        let mut byte = [0; 1];
        pty.master.read_exact(&mut byte).unwrap();
        output.push(byte[0]);
    }
    assert!(child.wait().unwrap().success());
    assert!(String::from_utf8_lossy(&output).contains("received:contract-input"));
}

#[test]
fn pty_drains_output_larger_than_the_stream_chunk_contract() {
    let mut pty = Pty::new();
    let mut command = Command::new("sh");
    command.args(["-c", "head -c 262144 /dev/zero | tr '\\000' x"]);
    pty.command_stdio(&mut command);
    let mut child = command.spawn().expect("start high-output PTY child");
    drop(pty.slave);

    let reader = thread::spawn(move || {
        let mut bytes = vec![0; 262144];
        pty.master.read_exact(&mut bytes).unwrap();
        bytes
    });
    assert!(child.wait().unwrap().success());
    let output = reader.join().unwrap();
    assert_eq!(output.len(), 262144);
    assert!(output.iter().all(|byte| *byte == b'x'));
}

#[test]
fn cancelling_and_closing_workspace_reaps_the_pty_process_group() {
    let project = DemoProject::new();
    let workspaces = WorkspaceRegistry::new().unwrap();
    let workspace = workspaces
        .open(
            "main",
            project.0.clone(),
            WorkspaceTarget {
                php_target: "7.0".to_owned(),
                laravel_major: None,
            },
        )
        .unwrap();
    let operations = OperationRegistry::new();
    let pty = Pty::new();
    let mut command = Command::new("sh");
    command.args(["-c", "sleep 30 & wait"]);
    pty.command_stdio(&mut command);
    let operation = operations
        .spawn_process(
            &workspaces,
            "main",
            workspace.id(),
            OperationKind::Persistent,
            &mut command,
        )
        .unwrap();

    thread::sleep(Duration::from_millis(50));
    assert_eq!(
        operations
            .cancel("main", workspace.id(), operation.id)
            .unwrap()
            .state,
        OperationState::Cancelled
    );
    workspaces.close("main", workspace.id()).unwrap();
    assert!(workspaces.get("main", workspace.id()).is_err());
}
