use super::*;

#[test]
fn account_precedes_environment_and_confirmation_never_overrides_it() {
    let account = Path::new("/bin/bash");
    let environment = Path::new("/bin/sh");
    for confirmed in [false, true] {
        let shell = resolve_shell(Some(account), Some(environment), confirmed).unwrap();
        assert_eq!(shell.path, account);
        assert_eq!(shell.origin, ShellOrigin::Account);
    }
    let shell = resolve_shell(Some(Path::new("relative")), Some(environment), false).unwrap();
    assert_eq!(shell.path, environment);
    assert_eq!(shell.origin, ShellOrigin::Environment);
}

#[test]
fn invalid_candidates_need_explicit_confirmation_of_fixed_fallback() {
    let invalid = Some(Path::new("/bin/sh -c"));
    assert!(matches!(
        resolve_shell(None, invalid, false),
        Err(TerminalError::ConfirmFallback)
    ));
    let shell = resolve_shell(None, invalid, true).unwrap();
    assert_eq!(shell.path, Path::new("/bin/sh"));
    assert_eq!(shell.origin, ShellOrigin::Fallback);
}

#[test]
fn reused_pid_cannot_disclose_another_process_folder() {
    let current = process_identity(std::process::id() as i32).unwrap();
    let stale = ProcessIdentity {
        start_ticks: current.start_ticks.wrapping_add(1),
        ..current
    };
    assert_eq!(leader_folder(stale), None);
}
