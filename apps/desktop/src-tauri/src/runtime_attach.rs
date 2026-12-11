//! Post-ready confirmation for a runtime this window attached to.
//!
//! The supervisor owns service readiness. A client that attaches to it must
//! distinguish "the verified runtime is gone" from "the last readiness probe
//! missed": `/health/ready` nests the API's own Semantic Core request, so one
//! probe can exceed a client budget while the identity stays fully valid —
//! and the supervisor itself stops a tree whose readiness does not recover.
//! Only an identity that stops verifying is a loss.

use std::time::Duration;

use crate::runtime_control::{is_identity_alive, read_status, RuntimeIdentity, RuntimeRoots};

/// Confirmed post-ready outcome for one attached runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttachedOutcome {
    /// The verified identity is still alive: keep the attached session.
    KeepReady,
    /// The runtime reported a clean stop outside this window.
    Stopped,
    /// The runtime is no longer usable; report this finite code.
    Degraded { code: String, service: Option<String> },
}

/// How long the identity is re-observed after a failed readiness tick before the
/// runtime is treated as gone. Covers one nested API readiness budget so a slow
/// dependency is not mistaken for a stopped runtime.
pub const ATTACHED_LOSS_CONFIRMATION: Duration = Duration::from_secs(3);

/// Whether one failed post-ready tick is a lost identity or only a missed probe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttachedLoss {
    Transient,
    Lost,
}

/// Confirm one failed post-ready tick instead of trusting it as a stop.
///
/// Readiness is deliberately not consulted here: the supervisor stops its own
/// tree when readiness does not recover, so an identity that still verifies is
/// never reported as lost on the strength of one client probe.
#[must_use]
pub fn confirm_attached_loss(
    roots: &RuntimeRoots<'_>,
    identity: &RuntimeIdentity,
    confirmation: Duration,
) -> AttachedLoss {
    confirm_loss_with(|| is_identity_alive(roots, identity), confirmation)
}

/// Classify one failed post-ready tick from its confirmed identity observation.
#[must_use]
pub fn attached_post_ready_outcome(
    roots: &RuntimeRoots<'_>,
    identity: &RuntimeIdentity,
    confirmation: Duration,
) -> AttachedOutcome {
    if confirm_attached_loss(roots, identity, confirmation) == AttachedLoss::Transient {
        return AttachedOutcome::KeepReady;
    }
    let status = read_status(roots.data_root);
    let same = status.as_ref().is_some_and(|status| {
        status.runtime_id.as_deref() == Some(identity.runtime_id.as_str())
            && status.manager_pid == Some(identity.manager_pid)
    });
    if same && status.as_ref().and_then(|status| status.state.as_deref()) == Some("stopped") {
        return AttachedOutcome::Stopped;
    }
    let (code, service) = status
        .filter(|_| same)
        .and_then(|status| {
            status
                .failure_code
                .map(|code| (code, status.failure_service))
        })
        .unwrap_or_else(|| ("RUNTIME_IDENTITY_LOST".to_string(), None));
    AttachedOutcome::Degraded { code, service }
}

fn confirm_loss_with(mut identity_alive: impl FnMut() -> bool, confirmation: Duration) -> AttachedLoss {
    let started = std::time::Instant::now();
    loop {
        if identity_alive() {
            return AttachedLoss::Transient;
        }
        if started.elapsed() >= confirmation {
            return AttachedLoss::Lost;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}

#[cfg(test)]
mod tests {
    use super::{confirm_loss_with, AttachedLoss};

    #[test]
    fn one_missed_readiness_probe_is_not_a_lost_runtime() {
        // Readiness is the supervisor's concern; a live identity is not lost.
        assert_eq!(
            confirm_loss_with(|| true, std::time::Duration::ZERO),
            AttachedLoss::Transient
        );
    }

    #[test]
    fn an_identity_that_no_longer_verifies_is_lost() {
        assert_eq!(
            confirm_loss_with(|| false, std::time::Duration::ZERO),
            AttachedLoss::Lost
        );
    }

    #[test]
    fn an_identity_that_stops_verifying_then_recovers_is_transient() {
        let mut alive = false;
        assert_eq!(
            confirm_loss_with(
                || {
                    alive = !alive;
                    alive
                },
                std::time::Duration::from_millis(400)
            ),
            AttachedLoss::Transient
        );
    }
}
