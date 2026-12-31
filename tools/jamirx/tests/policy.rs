use jamirx_probes::policy::*;
use std::time::Duration;

fn snapshot(frame: u64, view: View) -> Snapshot {
    Snapshot {
        session: 1,
        surface: 2,
        focused: true,
        windows: 1,
        frame,
        elapsed: Duration::ZERO,
        view,
    }
}

fn captured(scenario: Scenario) -> Policy {
    let mut policy = Policy::new(scenario, 1, 2);
    policy
        .request(&snapshot(1, View::Form), Action::Capture)
        .unwrap();
    policy.confirm(&snapshot(2, View::Form), 1).unwrap();
    policy
}

fn field() -> Policy {
    let mut policy = captured(Scenario::Edit);
    policy
        .request(&snapshot(3, View::Form), Action::Click { x: 10, y: 20 })
        .unwrap();
    policy.confirm(&snapshot(4, View::Field), 0).unwrap();
    policy
}

#[test]
fn edit_requires_each_transition() {
    let mut policy = field();
    policy
        .request(
            &snapshot(5, View::Field),
            Action::Text {
                field: 1,
                value: "demo",
            },
        )
        .unwrap();
    policy.confirm(&snapshot(6, View::Field), 0).unwrap();
    policy
        .request(&snapshot(7, View::Field), Action::Enter)
        .unwrap();
    policy.confirm(&snapshot(8, View::Saved), 0).unwrap();
    assert_eq!(
        policy.request(&snapshot(9, View::Form), Action::Capture),
        Err(Denial::Unexpected)
    );
}

#[test]
fn rejects_wrong_scope_and_bounds() {
    for (scenario, x, y) in [
        (Scenario::Observe, 10, 20),
        (Scenario::Edit, 9, 20),
        (Scenario::Edit, 30, 20),
        (Scenario::Edit, 10, 19),
        (Scenario::Edit, 10, 40),
    ] {
        assert_eq!(
            captured(scenario).request(&snapshot(3, View::Form), Action::Click { x, y }),
            Err(Denial::Unexpected)
        );
    }
    for action in [
        Action::Other,
        Action::Enter,
        Action::Text {
            field: 2,
            value: "demo",
        },
        Action::Text {
            field: 1,
            value: "demo\n",
        },
    ] {
        assert_eq!(
            field().request(&snapshot(5, View::Field), action),
            Err(Denial::Unexpected)
        );
    }
}

#[test]
fn confirmation_rechecks_target_and_latches_failure() {
    for bad in [
        Snapshot {
            session: 3,
            ..snapshot(2, View::Form)
        },
        Snapshot {
            surface: 3,
            ..snapshot(2, View::Form)
        },
        Snapshot {
            focused: false,
            ..snapshot(2, View::Form)
        },
        Snapshot {
            windows: 2,
            ..snapshot(2, View::Form)
        },
    ] {
        let mut policy = Policy::new(Scenario::Edit, 1, 2);
        policy
            .request(&snapshot(1, View::Form), Action::Capture)
            .unwrap();
        assert_eq!(policy.confirm(&bad, 1), Err(Denial::Target));
        assert_eq!(
            policy.confirm(&snapshot(3, View::Form), 1),
            Err(Denial::Stopped)
        );
    }
}

#[test]
fn blocks_replay_overlap_timeout_and_cancel() {
    let mut policy = captured(Scenario::Edit);
    assert_eq!(
        policy.request(&snapshot(2, View::Form), Action::Capture),
        Err(Denial::Frame)
    );
    let mut policy = Policy::new(Scenario::Edit, 1, 2);
    policy
        .request(&snapshot(1, View::Form), Action::Capture)
        .unwrap();
    assert_eq!(
        policy.request(&snapshot(2, View::Form), Action::Capture),
        Err(Denial::Pending)
    );
    let mut policy = captured(Scenario::Edit);
    let late = Snapshot {
        elapsed: Duration::from_secs(600),
        ..snapshot(3, View::Form)
    };
    assert_eq!(policy.request(&late, Action::Capture), Err(Denial::Timeout));
    let mut policy = field();
    policy.cancel();
    assert_eq!(
        policy.request(&snapshot(5, View::Field), Action::Enter),
        Err(Denial::Stopped)
    );
}

#[test]
fn rejects_missing_excessive_or_ambiguous_capture() {
    for (view, bytes, error) in [
        (View::Form, 0, Denial::Unexpected),
        (View::Form, 64 * 1024 * 1024 + 1, Denial::Limit),
        (View::Unknown, 1, Denial::Unexpected),
    ] {
        let mut policy = Policy::new(Scenario::Observe, 1, 2);
        policy
            .request(&snapshot(1, View::Form), Action::Capture)
            .unwrap();
        assert_eq!(policy.confirm(&snapshot(2, view), bytes), Err(error));
    }
}

#[test]
fn rejects_zero_identity_and_zero_frame() {
    for (session, surface) in [(0, 2), (1, 0)] {
        let mut policy = Policy::new(Scenario::Observe, session, surface);
        assert_eq!(
            policy.request(&snapshot(1, View::Form), Action::Capture),
            Err(Denial::Stopped)
        );
    }
    let mut policy = Policy::new(Scenario::Observe, 1, 2);
    assert_eq!(
        policy.request(&snapshot(0, View::Form), Action::Capture),
        Err(Denial::Frame)
    );
    assert_eq!(
        policy.request(&snapshot(1, View::Form), Action::Capture),
        Err(Denial::Stopped)
    );
}

#[test]
fn cancellation_during_pending_action_rejects_confirmation() {
    let mut policy = Policy::new(Scenario::Edit, 1, 2);
    policy
        .request(&snapshot(1, View::Form), Action::Capture)
        .unwrap();
    policy.cancel();
    assert_eq!(
        policy.confirm(&snapshot(2, View::Form), 1),
        Err(Denial::Stopped)
    );
}
