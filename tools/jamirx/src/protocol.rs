//! Modelo sintético, em memória, de uma execução e uma ação da ADR 042.
//!
//! Não serializa pacotes, autentica pares, consulta compositor, observa clientes,
//! impõe prazos reais ou prova isolamento/entrega. Chamadores de testes fornecem
//! identidades e sinais fictícios; nenhuma transição autoriza execução gráfica.
//! ACK e observação vêm de canais distintos e podem chegar em qualquer ordem.
//! Sua correlação por campos não demonstra causalidade, autenticidade ou integridade.
//! Uma ação por instância impede modelar ledger de press/release entre passos.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ActionCode {
    PointerMovePreset,
    ButtonPressLeft,
    ButtonReleaseLeft,
    KeyPressPreset,
    KeyReleasePreset,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TargetRole {
    C1,
    C2,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SeatTag {
    Test,
    Other,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Plan {
    pub run_id: u64,
    pub scenario_id: u64,
    pub policy_digest: [u8; 32],
    pub step: u64,
    pub window_id: u64,
    pub action: ActionCode,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BindingReady {
    pub run_id: u64,
    pub scenario_id: u64,
    pub policy_digest: [u8; 32],
    pub epoch: u64,
    pub role: TargetRole,
    pub seat: SeatTag,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BeginObservation {
    pub run_id: u64,
    pub step: u64,
    pub window_id: u64,
    pub epoch: u64,
    pub action: ActionCode,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Action {
    pub run_id: u64,
    pub step: u64,
    pub code: ActionCode,
    pub expected_binding_epoch: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Verdict {
    DeliveredExpected,
    DeliveredOther,
    NoDeliveryInWindow,
    Inconclusive,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Observation {
    pub run_id: u64,
    pub step: u64,
    pub window_id: u64,
    pub verdict: Verdict,
    /// Claims about a synthetic event; None means no event was identified.
    pub action: Option<ActionCode>,
    pub recipient: Option<TargetRole>,
    pub seat: Option<SeatTag>,
    /// The test model cannot authenticate this claim.
    pub positive_control_valid: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StopReason {
    Revoked,
    FocusChanged,
    TargetChanged,
    PeerLost,
    Timeout,
    Cancelled,
    LimitExceeded,
    ProtocolViolation,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    DeliveredExpected,
    DeliveredOther,
    NoDeliveryInWindow,
    Inconclusive,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    AwaitBinding,
    Ready,
    AwaitObserver,
    AwaitResults,
    Finished(Outcome),
    Stopped(StopReason),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refusal {
    Stopped,
    WrongOrder,
    IdentityMismatch,
    EpochMismatch,
    Duplicate,
}

/// `possible_delivery` remains true after an action is issued, even if the
/// simulated observer later claims no delivery. No rollback is inferred.
#[derive(Debug)]
pub struct Protocol {
    plan: Plan,
    phase: Phase,
    epoch: Option<u64>,
    action_issued: bool,
    dispatch_attempted: bool,
    observation: Option<Observation>,
    possible_delivery: bool,
}

impl Protocol {
    pub fn new(plan: Plan) -> Self {
        Self {
            plan,
            phase: Phase::AwaitBinding,
            epoch: None,
            action_issued: false,
            dispatch_attempted: false,
            observation: None,
            possible_delivery: false,
        }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }
    pub fn action_issued(&self) -> bool {
        self.action_issued
    }
    pub fn has_dispatch_attempt(&self) -> bool {
        self.dispatch_attempted
    }
    pub fn possible_delivery(&self) -> bool {
        self.possible_delivery
    }
    /// A press might remain held after an uncertain dispatch. This model never
    /// synthesizes a cleanup release or assumes it would reach the same target.
    pub fn possible_pressed_input(&self) -> bool {
        self.possible_delivery
            && matches!(
                self.plan.action,
                ActionCode::ButtonPressLeft | ActionCode::KeyPressPreset
            )
    }

    fn active(&self) -> Result<(), Refusal> {
        if matches!(self.phase, Phase::Stopped(_) | Phase::Finished(_)) {
            Err(Refusal::Stopped)
        } else {
            Ok(())
        }
    }

    fn violation(&mut self, refusal: Refusal) -> Refusal {
        self.phase = Phase::Stopped(StopReason::ProtocolViolation);
        self.epoch = None;
        refusal
    }

    pub fn binding_ready(&mut self, ready: BindingReady) -> Result<(), Refusal> {
        self.active()?;
        if self.phase != Phase::AwaitBinding {
            return Err(self.violation(Refusal::Duplicate));
        }
        if ready.run_id != self.plan.run_id
            || ready.scenario_id != self.plan.scenario_id
            || ready.policy_digest != self.plan.policy_digest
            || ready.role != TargetRole::C1
            || ready.seat != SeatTag::Test
        {
            return Err(self.violation(Refusal::IdentityMismatch));
        }
        if ready.epoch == 0 {
            return Err(self.violation(Refusal::EpochMismatch));
        }
        self.epoch = Some(ready.epoch);
        self.phase = Phase::Ready;
        Ok(())
    }

    pub fn begin_observation(&mut self) -> Result<BeginObservation, Refusal> {
        self.active()?;
        if self.phase != Phase::Ready {
            return Err(self.violation(Refusal::WrongOrder));
        }
        let epoch = self
            .epoch
            .ok_or_else(|| self.violation(Refusal::EpochMismatch))?;
        self.phase = Phase::AwaitObserver;
        Ok(BeginObservation {
            run_id: self.plan.run_id,
            step: self.plan.step,
            window_id: self.plan.window_id,
            epoch,
            action: self.plan.action,
        })
    }

    pub fn observation_ready(
        &mut self,
        run_id: u64,
        step: u64,
        window_id: u64,
    ) -> Result<Action, Refusal> {
        self.active()?;
        if self.phase != Phase::AwaitObserver {
            return Err(self.violation(Refusal::WrongOrder));
        }
        if (run_id, step, window_id) != (self.plan.run_id, self.plan.step, self.plan.window_id) {
            return Err(self.violation(Refusal::IdentityMismatch));
        }
        let epoch = self
            .epoch
            .ok_or_else(|| self.violation(Refusal::EpochMismatch))?;
        self.action_issued = true;
        self.possible_delivery = true;
        self.phase = Phase::AwaitResults;
        Ok(Action {
            run_id,
            step,
            code: self.plan.action,
            expected_binding_epoch: epoch,
        })
    }

    pub fn dispatch_attempted(
        &mut self,
        run_id: u64,
        step: u64,
        epoch: u64,
    ) -> Result<(), Refusal> {
        self.active()?;
        if self.phase != Phase::AwaitResults {
            return Err(self.violation(Refusal::WrongOrder));
        }
        if self.dispatch_attempted {
            return Err(self.violation(Refusal::Duplicate));
        }
        if (run_id, step) != (self.plan.run_id, self.plan.step) {
            return Err(self.violation(Refusal::IdentityMismatch));
        }
        if self.epoch != Some(epoch) {
            return Err(self.violation(Refusal::EpochMismatch));
        }
        self.dispatch_attempted = true;
        self.complete_if_possible();
        Ok(())
    }

    pub fn observation(&mut self, observation: Observation) -> Result<(), Refusal> {
        self.active()?;
        if self.phase != Phase::AwaitResults {
            return Err(self.violation(Refusal::WrongOrder));
        }
        if self.observation.is_some() {
            return Err(self.violation(Refusal::Duplicate));
        }
        if (observation.run_id, observation.step, observation.window_id)
            != (self.plan.run_id, self.plan.step, self.plan.window_id)
        {
            return Err(self.violation(Refusal::IdentityMismatch));
        }
        self.observation = Some(observation);
        self.complete_if_possible();
        Ok(())
    }

    fn complete_if_possible(&mut self) {
        if !self.dispatch_attempted {
            return;
        }
        if let Some(observation) = self.observation {
            let claim_consistent = match observation.verdict {
                Verdict::DeliveredExpected => {
                    observation.action == Some(self.plan.action)
                        && observation.recipient == Some(TargetRole::C1)
                        && observation.seat == Some(SeatTag::Test)
                }
                Verdict::DeliveredOther => {
                    observation.action == Some(self.plan.action)
                        && observation.recipient.is_some()
                        && observation.seat.is_some()
                        && (observation.recipient != Some(TargetRole::C1)
                            || observation.seat != Some(SeatTag::Test))
                }
                Verdict::NoDeliveryInWindow => {
                    observation.action.is_none()
                        && observation.recipient.is_none()
                        && observation.seat.is_none()
                }
                Verdict::Inconclusive => true,
            };
            let outcome = if !observation.positive_control_valid || !claim_consistent {
                Outcome::Inconclusive
            } else {
                match observation.verdict {
                    Verdict::DeliveredExpected => Outcome::DeliveredExpected,
                    Verdict::DeliveredOther => Outcome::DeliveredOther,
                    Verdict::NoDeliveryInWindow => Outcome::NoDeliveryInWindow,
                    Verdict::Inconclusive => Outcome::Inconclusive,
                }
            };
            self.phase = Phase::Finished(outcome);
            self.epoch = None;
        }
    }

    /// Revocation, cancellation, deadline and participant failures permanently
    /// invalidate the epoch. A fresh BindingReady cannot resume this run.
    pub fn stop(&mut self, reason: StopReason) {
        if !matches!(self.phase, Phase::Finished(_)) {
            self.phase = Phase::Stopped(reason);
            self.epoch = None;
        }
    }

    pub fn binding_revoked(&mut self, run_id: u64, epoch: u64) -> Result<(), Refusal> {
        self.active()?;
        if run_id != self.plan.run_id {
            return Err(self.violation(Refusal::IdentityMismatch));
        }
        if self.epoch != Some(epoch) {
            return Err(self.violation(Refusal::EpochMismatch));
        }
        self.stop(StopReason::Revoked);
        Ok(())
    }
}
