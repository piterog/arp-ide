use super::*;
use arp_poc::core::workspace::WorkspaceTrust;

fn target(php: &str) -> WorkspaceTarget {
    WorkspaceTarget {
        php_target: php.into(),
        laravel_major: None,
    }
}

#[test]
fn changing_target_during_initialization_collects_old_process() {
    while_initializing(|service, registry, id| {
        let updated = service.set_target(registry, "main", id, 0, target("8.2"))?;
        let snapshot = serde_json::to_value(updated).unwrap();
        assert_eq!(snapshot["analysis"]["generation"], 1);
        assert_eq!(snapshot["analysis"]["source"], "manual");
        assert_eq!(snapshot["analysis"]["target"]["phpTarget"], "8.2");
        Ok(())
    });
}

#[test]
fn target_change_requires_live_generation_and_window_and_never_grants_trust() {
    let project = DemoProject::new();
    let registry = WorkspaceRegistry::new().unwrap();
    let first = project.open(&registry, "main");
    let second = project.open(&registry, "other");
    let service = LanguageService::default();
    for (window, php, error) in [
        ("other", "8.2", LanguageError::Unauthorized),
        ("main", "5.6", LanguageError::InvalidInput),
    ] {
        assert_eq!(
            service
                .set_target(&registry, window, first.id(), 0, target(php))
                .err(),
            Some(error)
        );
    }
    let updated = service
        .set_target(&registry, "main", first.id(), 0, target("8.2"))
        .unwrap();
    assert_eq!(updated.trust(), WorkspaceTrust::Untrusted);
    assert_eq!(
        service
            .set_target(&registry, "main", first.id(), 0, target("7.4"))
            .err(),
        Some(LanguageError::Conflict)
    );
    let other = serde_json::to_value(registry.get("other", second.id()).unwrap()).unwrap();
    assert_eq!(other["analysis"]["generation"], 0);
    assert_eq!(other["analysis"]["target"]["phpTarget"], "7.0");
    registry.begin_close("main", first.id()).unwrap();
    assert_eq!(
        service
            .set_target(&registry, "main", first.id(), 1, target("8.4"))
            .err(),
        Some(LanguageError::Unauthorized)
    );
}
