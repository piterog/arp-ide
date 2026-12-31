use jamirx_probes::report::{
    Absence, Evidence, Execution, MAX_SYNTHETIC_STEPS, Observation, Report, State, Step,
};

const OBSERVED: Step = Step {
    id: 1,
    observation: Observation::Matched,
    evidence: Evidence::SyntheticReference(1),
};

#[test]
fn absence_reasons_must_match_execution_and_record_type() {
    for (execution, reason) in [
        (Execution::NotStarted, Absence::ObserverUnavailable),
        (Execution::NotStarted, Absence::Cancelled),
        (Execution::Finished, Absence::EvidenceUnavailable),
    ] {
        let report = Report {
            execution,
            planned_ids: &[1],
            steps: &[Step {
                id: 1,
                observation: Observation::Absent(reason),
                evidence: Evidence::Absent(Absence::EvidenceUnavailable),
            }],
        };
        assert_eq!(report.state(), State::Invalid);
    }
}

#[test]
fn finished_without_steps_is_incomplete() {
    let report = Report {
        execution: Execution::Finished,
        planned_ids: &[1],
        steps: &[],
    };
    assert_eq!(report.state(), State::Incomplete);
}

#[test]
fn missing_observation_prevents_completion() {
    let missing = Step {
        id: 2,
        observation: Observation::Absent(Absence::ObserverUnavailable),
        ..OBSERVED
    };
    let report = Report {
        execution: Execution::Finished,
        planned_ids: &[1, 2],
        steps: &[OBSERVED, missing],
    };
    assert_eq!(report.state(), State::Incomplete);
}

#[test]
fn observed_step_can_document_unavailable_evidence() {
    let report = Report {
        execution: Execution::Finished,
        planned_ids: &[1],
        steps: &[Step {
            evidence: Evidence::Absent(Absence::EvidenceUnavailable),
            ..OBSERVED
        }],
    };
    assert_eq!(report.state(), State::Completed);
}

#[test]
fn interruption_preserves_unexecuted_step() {
    let pending = Step {
        id: 2,
        observation: Observation::Absent(Absence::NotExecuted),
        evidence: Evidence::Absent(Absence::Cancelled),
    };
    let report = Report {
        execution: Execution::Interrupted,
        planned_ids: &[1, 2],
        steps: &[OBSERVED, pending],
    };
    assert_eq!(report.state(), State::Interrupted);
    assert_eq!(report.steps[1], pending);
}

#[test]
fn documented_divergence_completes_coverage_only() {
    let report = Report {
        execution: Execution::Finished,
        planned_ids: &[1],
        steps: &[Step {
            observation: Observation::Diverged,
            ..OBSERVED
        }],
    };
    assert_eq!(report.state(), State::Completed);
    assert_eq!(report.steps[0].observation, Observation::Diverged);
}

#[test]
fn missing_id_prevents_completion() {
    for (planned_ids, expected) in [(&[1, 2][..], State::Incomplete), (&[], State::Invalid)] {
        let report = Report {
            execution: Execution::Finished,
            planned_ids,
            steps: &[OBSERVED],
        };
        assert_eq!(report.state(), expected);
    }
}

#[test]
fn contradictory_steps_are_invalid_even_when_interrupted() {
    for execution in [
        Execution::Interrupted,
        Execution::Finished,
        Execution::Failed,
        Execution::Blocked,
        Execution::Running,
        Execution::NotStarted,
    ] {
        for reason in [Absence::Cancelled, Absence::NotExecuted] {
            let report = Report {
                execution,
                planned_ids: &[1],
                steps: &[Step {
                    evidence: Evidence::Absent(reason),
                    ..OBSERVED
                }],
            };
            assert_eq!(report.state(), State::Invalid);
            assert_eq!(report.execution, execution);
        }
    }
}

#[test]
fn unstarted_execution_cannot_contain_observed_steps() {
    let report = Report {
        execution: Execution::NotStarted,
        planned_ids: &[1],
        steps: &[OBSERVED],
    };
    assert_eq!(report.state(), State::Invalid);
    assert_eq!(report.execution, Execution::NotStarted);
}

#[test]
fn invalid_ids_override_every_execution_state() {
    let pending = Step {
        observation: Observation::Absent(Absence::NotExecuted),
        evidence: Evidence::Absent(Absence::NotExecuted),
        ..OBSERVED
    };
    for execution in [
        Execution::NotStarted,
        Execution::Running,
        Execution::Blocked,
        Execution::Interrupted,
        Execution::Failed,
        Execution::Finished,
    ] {
        let step = if execution == Execution::NotStarted {
            pending
        } else {
            OBSERVED
        };
        let unknown = Step { id: 3, ..step };
        for (planned_ids, steps) in [
            (&[1, 1][..], &[step][..]),
            (&[1, 2], &[step, step]),
            (&[1, 2], &[step, unknown]),
        ] {
            let report = Report {
                execution,
                planned_ids,
                steps,
            };
            assert_eq!(report.state(), State::Invalid);
        }
    }
}

#[test]
fn distinct_planned_ids_complete_regardless_of_record_order() {
    let report = Report {
        execution: Execution::Finished,
        planned_ids: &[1, 7],
        steps: &[Step { id: 7, ..OBSERVED }, OBSERVED],
    };
    assert_eq!(report.state(), State::Completed);
}

#[test]
fn oversized_synthetic_plan_is_rejected_before_processing() {
    let planned_ids: Vec<_> = (0..=MAX_SYNTHETIC_STEPS as u32).collect();
    let report = Report {
        execution: Execution::NotStarted,
        planned_ids: &planned_ids,
        steps: &[],
    };
    assert_eq!(report.state(), State::Invalid);
    let within_limit = Report {
        planned_ids: &planned_ids[..MAX_SYNTHETIC_STEPS],
        ..report
    };
    assert_eq!(within_limit.state(), State::NotStarted);
}
