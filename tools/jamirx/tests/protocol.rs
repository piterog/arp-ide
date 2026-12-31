use jamirx_probes::protocol::*;

fn plan(action: ActionCode) -> Plan {
    Plan {
        run_id: 71,
        scenario_id: 4,
        policy_digest: [9; 32],
        step: 1,
        window_id: 20,
        action,
    }
}

fn binding() -> BindingReady {
    BindingReady {
        run_id: 71,
        scenario_id: 4,
        policy_digest: [9; 32],
        epoch: 8,
        role: TargetRole::C1,
        seat: SeatTag::Test,
    }
}

fn prepared(action: ActionCode) -> Protocol {
    let mut model = Protocol::new(plan(action));
    model.binding_ready(binding()).unwrap();
    assert_eq!(model.begin_observation().unwrap().epoch, 8);
    model
}

fn issued(action: ActionCode) -> Protocol {
    let mut model = prepared(action);
    assert_eq!(
        model
            .observation_ready(71, 1, 20)
            .unwrap()
            .expected_binding_epoch,
        8
    );
    model
}

fn observed(verdict: Verdict, positive_control_valid: bool) -> Observation {
    let (action, recipient, seat) = match verdict {
        Verdict::DeliveredExpected => (
            Some(ActionCode::PointerMovePreset),
            Some(TargetRole::C1),
            Some(SeatTag::Test),
        ),
        Verdict::DeliveredOther => (
            Some(ActionCode::PointerMovePreset),
            Some(TargetRole::C2),
            Some(SeatTag::Test),
        ),
        Verdict::NoDeliveryInWindow | Verdict::Inconclusive => (None, None, None),
    };
    Observation {
        run_id: 71,
        step: 1,
        window_id: 20,
        verdict,
        action,
        recipient,
        seat,
        positive_control_valid,
    }
}

#[test]
fn action_requires_binding_and_observer_ready() {
    let mut model = Protocol::new(plan(ActionCode::PointerMovePreset));
    assert_eq!(model.observation_ready(71, 1, 20), Err(Refusal::WrongOrder));
    assert_eq!(model.phase(), Phase::Stopped(StopReason::ProtocolViolation));
    assert!(!model.action_issued());

    let mut model = prepared(ActionCode::PointerMovePreset);
    assert!(!model.action_issued());
    let action = model.observation_ready(71, 1, 20).unwrap();
    assert_eq!(action.code, ActionCode::PointerMovePreset);
    assert!(model.action_issued());
    assert!(model.possible_delivery());
}

#[test]
fn mismatched_binding_and_ready_fail_closed() {
    let mut model = Protocol::new(plan(ActionCode::PointerMovePreset));
    let mut forged = binding();
    forged.policy_digest = [0; 32];
    assert_eq!(model.binding_ready(forged), Err(Refusal::IdentityMismatch));
    assert_eq!(model.binding_ready(binding()), Err(Refusal::Stopped));

    let mut model = prepared(ActionCode::PointerMovePreset);
    assert_eq!(
        model.observation_ready(71, 2, 20),
        Err(Refusal::IdentityMismatch)
    );
    assert!(!model.action_issued());
}

#[test]
fn duplicate_ready_and_epoch_reuse_cannot_reauthorize() {
    let mut model = Protocol::new(plan(ActionCode::PointerMovePreset));
    model.binding_ready(binding()).unwrap();
    assert_eq!(model.binding_ready(binding()), Err(Refusal::Duplicate));
    assert_eq!(model.binding_ready(binding()), Err(Refusal::Stopped));

    let mut model = prepared(ActionCode::PointerMovePreset);
    model.binding_revoked(71, 8).unwrap();
    assert_eq!(model.binding_ready(binding()), Err(Refusal::Stopped));
    assert_eq!(model.observation_ready(71, 1, 20), Err(Refusal::Stopped));
    assert!(!model.possible_delivery());
}

#[test]
fn revocation_and_timeout_after_action_keep_effect_uncertain() {
    for reason in [
        StopReason::Cancelled,
        StopReason::Timeout,
        StopReason::FocusChanged,
        StopReason::PeerLost,
        StopReason::LimitExceeded,
    ] {
        let mut model = issued(ActionCode::ButtonPressLeft);
        model.stop(reason);
        assert_eq!(model.phase(), Phase::Stopped(reason));
        assert!(model.possible_delivery());
        assert!(model.possible_pressed_input());
        assert_eq!(model.dispatch_attempted(71, 1, 8), Err(Refusal::Stopped));
    }

    let mut model = issued(ActionCode::KeyPressPreset);
    model.binding_revoked(71, 8).unwrap();
    assert!(model.possible_pressed_input());
    assert_eq!(model.phase(), Phase::Stopped(StopReason::Revoked));
}

#[test]
fn attempt_alone_is_never_delivery_and_observation_must_match() {
    let mut model = issued(ActionCode::PointerMovePreset);
    model.dispatch_attempted(71, 1, 8).unwrap();
    assert!(model.has_dispatch_attempt());
    assert_eq!(model.phase(), Phase::AwaitResults);
    let mut wrong = observed(Verdict::DeliveredExpected, true);
    wrong.window_id = 21;
    assert_eq!(model.observation(wrong), Err(Refusal::IdentityMismatch));
    assert_eq!(model.phase(), Phase::Stopped(StopReason::ProtocolViolation));
    assert!(model.possible_delivery());
}

#[test]
fn channels_may_report_in_either_order_but_both_are_required() {
    for observation_first in [false, true] {
        let mut model = issued(ActionCode::PointerMovePreset);
        if observation_first {
            model
                .observation(observed(Verdict::DeliveredExpected, true))
                .unwrap();
            assert_eq!(model.phase(), Phase::AwaitResults);
            model.dispatch_attempted(71, 1, 8).unwrap();
        } else {
            model.dispatch_attempted(71, 1, 8).unwrap();
            model
                .observation(observed(Verdict::DeliveredExpected, true))
                .unwrap();
        }
        assert_eq!(model.phase(), Phase::Finished(Outcome::DeliveredExpected));
        assert_eq!(model.binding_ready(binding()), Err(Refusal::Stopped));
    }
}

#[test]
fn negative_requires_positive_control_and_is_window_limited() {
    let mut model = issued(ActionCode::PointerMovePreset);
    model.dispatch_attempted(71, 1, 8).unwrap();
    model
        .observation(observed(Verdict::NoDeliveryInWindow, false))
        .unwrap();
    assert_eq!(model.phase(), Phase::Finished(Outcome::Inconclusive));

    let mut model = issued(ActionCode::PointerMovePreset);
    model.dispatch_attempted(71, 1, 8).unwrap();
    model
        .observation(observed(Verdict::NoDeliveryInWindow, true))
        .unwrap();
    assert_eq!(model.phase(), Phase::Finished(Outcome::NoDeliveryInWindow));
    assert!(model.possible_delivery());
}

#[test]
fn duplicate_and_wrong_epoch_stop_without_retry() {
    let mut model = issued(ActionCode::PointerMovePreset);
    assert_eq!(
        model.dispatch_attempted(71, 1, 9),
        Err(Refusal::EpochMismatch)
    );
    assert_eq!(model.dispatch_attempted(71, 1, 8), Err(Refusal::Stopped));

    let mut model = issued(ActionCode::PointerMovePreset);
    model
        .observation(observed(Verdict::Inconclusive, true))
        .unwrap();
    assert_eq!(
        model.observation(observed(Verdict::Inconclusive, true)),
        Err(Refusal::Duplicate)
    );
    assert_eq!(model.phase(), Phase::Stopped(StopReason::ProtocolViolation));
}

#[test]
fn second_signal_and_wrong_revocation_epoch_stop_run() {
    let mut model = issued(ActionCode::ButtonReleaseLeft);
    model.dispatch_attempted(71, 1, 8).unwrap();
    assert_eq!(model.dispatch_attempted(71, 1, 8), Err(Refusal::Duplicate));
    assert_eq!(model.phase(), Phase::Stopped(StopReason::ProtocolViolation));
    assert!(!model.possible_pressed_input());

    let mut model = prepared(ActionCode::KeyReleasePreset);
    assert_eq!(model.binding_revoked(71, 9), Err(Refusal::EpochMismatch));
    assert_eq!(model.observation_ready(71, 1, 20), Err(Refusal::Stopped));
}

#[test]
fn observed_other_and_inconclusive_stay_distinct() {
    let mut model = issued(ActionCode::PointerMovePreset);
    model.dispatch_attempted(71, 1, 8).unwrap();
    model
        .observation(observed(Verdict::DeliveredOther, true))
        .unwrap();
    assert_eq!(model.phase(), Phase::Finished(Outcome::DeliveredOther));

    let mut model = issued(ActionCode::PointerMovePreset);
    model.dispatch_attempted(71, 1, 8).unwrap();
    model
        .observation(observed(Verdict::Inconclusive, true))
        .unwrap();
    assert_eq!(model.phase(), Phase::Finished(Outcome::Inconclusive));

    let mut model = prepared(ActionCode::PointerMovePreset);
    model.stop(StopReason::TargetChanged);
    assert!(!model.possible_delivery());
}

#[test]
fn contradictory_observation_cannot_be_expected_delivery() {
    for (action, recipient, seat) in [
        (
            Some(ActionCode::ButtonPressLeft),
            Some(TargetRole::C1),
            Some(SeatTag::Test),
        ),
        (
            Some(ActionCode::PointerMovePreset),
            Some(TargetRole::C2),
            Some(SeatTag::Test),
        ),
        (
            Some(ActionCode::PointerMovePreset),
            Some(TargetRole::C1),
            Some(SeatTag::Other),
        ),
        (None, None, None),
    ] {
        let mut model = issued(ActionCode::PointerMovePreset);
        model.dispatch_attempted(71, 1, 8).unwrap();
        let mut claim = observed(Verdict::DeliveredExpected, true);
        claim.action = action;
        claim.recipient = recipient;
        claim.seat = seat;
        model.observation(claim).unwrap();
        assert_eq!(model.phase(), Phase::Finished(Outcome::Inconclusive));
    }
}

#[test]
fn delivered_other_requires_adverse_recipient_or_seat() {
    let mut model = issued(ActionCode::PointerMovePreset);
    model.dispatch_attempted(71, 1, 8).unwrap();
    let mut claim = observed(Verdict::DeliveredOther, true);
    claim.recipient = Some(TargetRole::C1);
    model.observation(claim).unwrap();
    assert_eq!(model.phase(), Phase::Finished(Outcome::Inconclusive));

    let mut model = issued(ActionCode::PointerMovePreset);
    model.dispatch_attempted(71, 1, 8).unwrap();
    let mut claim = observed(Verdict::DeliveredOther, true);
    claim.recipient = Some(TargetRole::C1);
    claim.seat = Some(SeatTag::Other);
    model.observation(claim).unwrap();
    assert_eq!(model.phase(), Phase::Finished(Outcome::DeliveredOther));
}
