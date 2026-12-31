//! Registros sintéticos de um cenário, mantidos apenas em memória.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    NotStarted,
    Running,
    Blocked,
    Interrupted,
    Failed,
    Invalid,
    Incomplete,
    Completed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Absence {
    NotExecuted,
    Cancelled,
    ObserverUnavailable,
    EvidenceUnavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Observation {
    Matched,
    Diverged,
    Absent(Absence),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Evidence {
    SyntheticReference(u32),
    Absent(Absence),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    pub id: u32,
    pub observation: Observation,
    pub evidence: Evidence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Execution {
    NotStarted,
    Running,
    Blocked,
    Interrupted,
    Failed,
    Finished,
}

pub struct Report<'a> {
    pub execution: Execution,
    pub planned_ids: &'a [u32],
    pub steps: &'a [Step],
}

/// Limite apenas da simulação em memória; não define o limite do produto.
pub const MAX_SYNTHETIC_STEPS: usize = 256;

impl Report<'_> {
    /// Conclusão indica cobertura do cenário, inclusive de divergências.
    pub fn state(&self) -> State {
        if self.planned_ids.len() > MAX_SYNTHETIC_STEPS || self.steps.len() > MAX_SYNTHETIC_STEPS {
            return State::Invalid;
        }
        let mut remaining = std::collections::HashSet::new();
        if self.planned_ids.iter().any(|id| !remaining.insert(*id))
            || self.steps.iter().any(|step| !remaining.remove(&step.id))
            || self
                .steps
                .iter()
                .any(|step| match (step.observation, step.evidence) {
                    (Observation::Absent(Absence::EvidenceUnavailable), _) => true,
                    (Observation::Absent(Absence::NotExecuted), Evidence::Absent(reason)) => {
                        self.execution == Execution::NotStarted && reason == Absence::Cancelled
                    }
                    _ if self.execution == Execution::NotStarted => true,
                    (
                        Observation::Absent(Absence::NotExecuted | Absence::Cancelled),
                        Evidence::SyntheticReference(_),
                    ) => true,
                    (
                        Observation::Absent(Absence::ObserverUnavailable),
                        Evidence::Absent(reason),
                    ) => reason == Absence::NotExecuted,
                    (Observation::Absent(_), _) => false,
                    (_, Evidence::Absent(reason)) => reason != Absence::EvidenceUnavailable,
                    _ => false,
                })
        {
            return State::Invalid;
        }
        match self.execution {
            Execution::NotStarted => State::NotStarted,
            Execution::Running => State::Running,
            Execution::Blocked => State::Blocked,
            Execution::Interrupted => State::Interrupted,
            Execution::Failed => State::Failed,
            Execution::Finished => {
                if self.steps.is_empty()
                    || !remaining.is_empty()
                    || self
                        .steps
                        .iter()
                        .any(|step| matches!(step.observation, Observation::Absent(_)))
                {
                    State::Incomplete
                } else {
                    State::Completed
                }
            }
        }
    }
}
