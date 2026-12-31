//! Roteiros fictícios. Os sinais recebidos são dados de teste não autenticados.
//!
//! Não conecta nem controla janelas e não verifica identidade, foco, tempo ou
//! evidência no ambiente. Não utilizar esta simulação para autorizar ações reais.
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Scenario {
    Observe,
    Edit,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action<'a> {
    Capture,
    Click { x: u16, y: u16 },
    Text { field: u8, value: &'a str },
    Enter,
    Other,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    Form,
    Field,
    Saved,
    Unknown,
}

pub struct Snapshot {
    pub session: u64,
    pub surface: u64,
    pub focused: bool,
    pub windows: u8,
    pub frame: u64,
    pub elapsed: Duration,
    pub view: View,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Denial {
    Stopped,
    Target,
    Frame,
    Timeout,
    Unexpected,
    Pending,
    Limit,
}

pub struct Policy {
    scenario: Scenario,
    session: u64,
    surface: u64,
    frame: u64,
    elapsed: Duration,
    step: usize,
    pending: bool,
    stopped: bool,
}

impl Policy {
    pub fn new(scenario: Scenario, session: u64, surface: u64) -> Self {
        Self {
            scenario,
            session,
            surface,
            frame: 0,
            elapsed: Duration::ZERO,
            step: 0,
            pending: false,
            stopped: session == 0 || surface == 0,
        }
    }

    pub fn cancel(&mut self) {
        self.stopped = true;
    }

    fn check(&mut self, snapshot: &Snapshot) -> Result<(), Denial> {
        if self.stopped {
            return Err(Denial::Stopped);
        }
        if snapshot.session != self.session
            || snapshot.surface != self.surface
            || !snapshot.focused
            || snapshot.windows != 1
        {
            return Err(Denial::Target);
        }
        if snapshot.elapsed < self.elapsed || snapshot.elapsed >= Duration::from_secs(600) {
            return Err(Denial::Timeout);
        }
        if snapshot.frame <= self.frame {
            return Err(Denial::Frame);
        }
        self.frame = snapshot.frame;
        self.elapsed = snapshot.elapsed;
        Ok(())
    }

    pub fn request(&mut self, snapshot: &Snapshot, action: Action<'_>) -> Result<(), Denial> {
        let result = self.check(snapshot).and_then(|()| {
            if self.pending {
                return Err(Denial::Pending);
            }
            let allowed = match (self.scenario, self.step, snapshot.view, action) {
                (_, 0, View::Form, Action::Capture) => true,
                (Scenario::Edit, 1, View::Form, Action::Click { x, y }) => {
                    (10..30).contains(&x) && (20..40).contains(&y)
                }
                (
                    Scenario::Edit,
                    2,
                    View::Field,
                    Action::Text {
                        field: 1,
                        value: "demo",
                    },
                ) => true,
                (Scenario::Edit, 3, View::Field, Action::Enter) => true,
                _ => false,
            };
            if !allowed {
                return Err(Denial::Unexpected);
            }
            self.pending = true;
            Ok(())
        });
        self.stopped |= result.is_err();
        result
    }

    pub fn confirm(&mut self, snapshot: &Snapshot, evidence_bytes: usize) -> Result<(), Denial> {
        let result = self.check(snapshot).and_then(|()| {
            let expected = match self.step {
                0 => View::Form,
                1 | 2 => View::Field,
                3 => View::Saved,
                _ => return Err(Denial::Unexpected),
            };
            if !self.pending || snapshot.view != expected {
                return Err(Denial::Unexpected);
            }
            if evidence_bytes > 64 * 1024 * 1024 {
                return Err(Denial::Limit);
            }
            if (self.step == 0) != (evidence_bytes > 0) {
                return Err(Denial::Unexpected);
            }
            self.pending = false;
            self.step += 1;
            Ok(())
        });
        self.stopped |= result.is_err();
        result
    }
}
