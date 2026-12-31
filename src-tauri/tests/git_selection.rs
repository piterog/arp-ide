use arp_poc::services::git_selection::{
    EditKind, SelectionError, SelectionOwner, SelectionPlan, SelectionRegistry,
    SelectionSessionError, SelectionView, inspect_attribute_report,
};
use sha2::{Digest, Sha256};

fn owner(window: &str) -> SelectionOwner {
    SelectionOwner {
        window: window.into(),
        workspace: serde_json::from_value(serde_json::json!(uuid::Uuid::new_v4())).unwrap(),
        trust_generation: 1,
    }
}

fn view() -> SelectionView {
    SelectionView {
        repository: (1, 2),
        git_directory: (1, 4),
        path_digest: Sha256::digest(b"file.txt").into(),
        file_identity: (1, 3),
        file_mode: 0o100644,
        file_times: (1, 2, 3, 4),
        head: Some("a".repeat(40)),
        head_reference_digest: [5; 32],
        index_digest: [1; 32],
        worktree_digest: [2; 32],
        source_content_digest: [6; 32],
        target_content_digest: [7; 32],
        policy_digest: Some([3; 32]),
        scope: arp_poc::services::git::GitComparisonScope::Unstaged,
    }
}

fn selected(plan: &SelectionPlan, kind: EditKind, line: &str) -> String {
    plan.edits()
        .iter()
        .find(|edit| edit.kind == kind && edit.line == line)
        .expect("expected change")
        .id
        .clone()
}

#[test]
fn attribute_report_requires_exact_records_for_the_selected_file() {
    let path = "src/example.php";
    let attrs = [
        "filter",
        "text",
        "eol",
        "working-tree-encoding",
        "ident",
        "crlf",
    ];
    let make = |value: &str| {
        attrs
            .iter()
            .flat_map(|name| format!("{path}\0{name}\0{value}\0").into_bytes())
            .collect::<Vec<_>>()
    };
    assert!(inspect_attribute_report(path, &make("unspecified")).is_ok());
    assert_eq!(
        inspect_attribute_report(path, &make("set")),
        Err(SelectionError::UnsupportedAttributes)
    );
    let mut wrong = make("unspecified");
    wrong[0] = b'x';
    assert_eq!(
        inspect_attribute_report(path, &wrong),
        Err(SelectionError::InvalidAttributeData)
    );
    let mut truncated = make("unspecified");
    truncated.pop();
    assert_eq!(
        inspect_attribute_report(path, &truncated),
        Err(SelectionError::InvalidAttributeData)
    );
    let mut duplicated = make("unspecified");
    duplicated.extend_from_slice(format!("{path}\0filter\0unspecified\0").as_bytes());
    assert_eq!(
        inspect_attribute_report(path, &duplicated),
        Err(SelectionError::InvalidAttributeData)
    );
}

#[test]
fn partial_replacement_preserves_unselected_lines_and_can_be_reversed() {
    let plan = SelectionPlan::new(b"one\nstaged\nthree\n", b"ONE\nstaged\nTHREE\n").unwrap();
    let remove = selected(&plan, EditKind::Remove, "one\n");
    let add = selected(&plan, EditKind::Add, "ONE\n");
    assert_eq!(
        plan.preview(&[remove, add]).unwrap(),
        b"ONE\nstaged\nthree\n"
    );
    let reverse = SelectionPlan::new(b"ONE\nstaged\nthree\n", b"one\nstaged\nthree\n").unwrap();
    let remove = selected(&reverse, EditKind::Remove, "ONE\n");
    let add = selected(&reverse, EditKind::Add, "one\n");
    assert_eq!(
        reverse.preview(&[remove, add]).unwrap(),
        b"one\nstaged\nthree\n"
    );
}

#[test]
fn removal_and_addition_can_be_selected_independently() {
    let plan = SelectionPlan::new(b"old\nkeep\n", b"new\nkeep\n").unwrap();
    let remove = selected(&plan, EditKind::Remove, "old\n");
    let add = selected(&plan, EditKind::Add, "new\n");
    assert_eq!(plan.preview(&[remove]).unwrap(), b"keep\n");
    assert_eq!(plan.preview(&[add]).unwrap(), b"old\nnew\nkeep\n");
}

#[test]
fn adjacent_line_changes_form_hunks_separated_by_unchanged_lines() {
    let plan = SelectionPlan::new(b"one\nmiddle\nthree\n", b"ONE\nmiddle\nTHREE\n").unwrap();
    let first = selected(&plan, EditKind::Remove, "one\n");
    let second = selected(&plan, EditKind::Remove, "three\n");
    let first_hunk = &plan
        .edits()
        .iter()
        .find(|edit| edit.id == first)
        .unwrap()
        .hunk_id;
    let second_hunk = &plan
        .edits()
        .iter()
        .find(|edit| edit.id == second)
        .unwrap()
        .hunk_id;
    assert_ne!(first_hunk, second_hunk);
    let first_edits: Vec<_> = plan
        .edits()
        .iter()
        .filter(|edit| &edit.hunk_id == first_hunk)
        .map(|edit| edit.id.clone())
        .collect();
    assert_eq!(first_edits.len(), 2);
    assert_eq!(plan.preview(&first_edits).unwrap(), b"ONE\nmiddle\nthree\n");
}

#[test]
fn preserves_bom_crlf_and_missing_final_newline_byte_for_byte() {
    let plan = SelectionPlan::new(b"\xef\xbb\xbfhead\r\nold", b"\xef\xbb\xbfhead\r\nnew").unwrap();
    let remove = selected(&plan, EditKind::Remove, "old");
    let add = selected(&plan, EditKind::Add, "new");
    assert_eq!(
        plan.preview(&[remove, add]).unwrap(),
        b"\xef\xbb\xbfhead\r\nnew"
    );
}

#[test]
fn selecting_first_line_preserves_bom_and_rejects_changing_it() {
    let plan = SelectionPlan::new(b"\xef\xbb\xbfold\nkeep\n", b"\xef\xbb\xbfnew\nkeep\n").unwrap();
    let remove = selected(&plan, EditKind::Remove, "old\n");
    let add = selected(&plan, EditKind::Add, "new\n");
    assert_eq!(plan.preview(&[remove]).unwrap(), b"\xef\xbb\xbfkeep\n");
    assert_eq!(
        plan.preview(&[add]).unwrap(),
        b"\xef\xbb\xbfold\nnew\nkeep\n"
    );
    assert_eq!(
        SelectionPlan::new(b"\xef\xbb\xbfold\n", b"new\n").unwrap_err(),
        SelectionError::UnsupportedText
    );
}

#[test]
fn rejects_selection_that_would_join_unterminated_line_to_another_line() {
    let plan = SelectionPlan::new(b"a", b"b\nc").unwrap();
    let add = selected(&plan, EditKind::Add, "b\n");
    assert_eq!(plan.preview(&[add]), Err(SelectionError::Ambiguous));
}

#[test]
fn repeated_lines_are_distinct_and_unknown_or_duplicate_ids_are_rejected() {
    let plan = SelectionPlan::new(b"same\nsame\n", b"same\nnew\nsame\nnew\n").unwrap();
    let edits: Vec<_> = plan
        .edits()
        .iter()
        .filter(|edit| edit.line == "new\n")
        .collect();
    assert_eq!(edits.len(), 2);
    assert_ne!(edits[0].id, edits[1].id);
    assert_eq!(
        plan.preview(&[edits[0].id.clone()]).unwrap(),
        b"same\nnew\nsame\n"
    );
    assert_eq!(
        plan.preview(&[edits[0].id.clone(), edits[0].id.clone()]),
        Err(SelectionError::InvalidSelection)
    );
    assert_eq!(
        plan.preview(&["outside-session".into()]),
        Err(SelectionError::InvalidSelection)
    );
    let other = SelectionPlan::new(b"same\nsame\n", b"same\nnew\nsame\nnew\n").unwrap();
    assert_eq!(
        plan.preview(&[other.edits()[0].id.clone()]),
        Err(SelectionError::InvalidSelection)
    );
    assert_eq!(plan.preview(&[]), Err(SelectionError::InvalidSelection));
}

#[test]
fn rejects_binary_invalid_utf8_and_excessive_input() {
    assert_eq!(
        SelectionPlan::new(b"a\0b", b"a").unwrap_err(),
        SelectionError::UnsupportedText
    );
    assert_eq!(
        SelectionPlan::new(b"\xff", b"a").unwrap_err(),
        SelectionError::UnsupportedText
    );
    assert_eq!(
        SelectionPlan::new("a\n".repeat(513).as_bytes(), b"a").unwrap_err(),
        SelectionError::LimitExceeded
    );
    assert_eq!(
        SelectionPlan::new(&vec![b'a'; 131_073], b"a").unwrap_err(),
        SelectionError::LimitExceeded
    );
}

#[test]
fn handles_the_supported_line_and_byte_boundaries() {
    let source = "a\n".repeat(512);
    let target = "b\n".repeat(512);
    let plan = SelectionPlan::new(source.as_bytes(), target.as_bytes()).unwrap();
    assert_eq!(plan.edits().len(), 1024);
    let ids = plan
        .edits()
        .iter()
        .map(|edit| edit.id.clone())
        .collect::<Vec<_>>();
    assert_eq!(plan.preview(&ids).unwrap(), target.as_bytes());
    let max_line = vec![b'a'; 131_072];
    assert!(SelectionPlan::new(&max_line, b"different").is_ok());

    let common = "x".repeat(254);
    let source = format!("{common}a\n").repeat(512);
    let target = format!("{common}b\n").repeat(512);
    assert_eq!(source.len(), 131_072);
    let plan = SelectionPlan::new(source.as_bytes(), target.as_bytes()).unwrap();
    let additions = plan
        .edits()
        .iter()
        .filter(|edit| edit.kind == EditKind::Add)
        .map(|edit| edit.id.clone())
        .collect::<Vec<_>>();
    let result = plan.preview(&additions).unwrap();
    assert_eq!(result.len(), 262_144);
    assert!(result.starts_with(source.as_bytes()));
    assert!(result.ends_with(target.as_bytes()));
}

#[test]
fn debug_output_does_not_contain_project_text() {
    let plan = SelectionPlan::new(b"base\n", b"ARP_SYNTHETIC_PRIVATE_MARKER\n").unwrap();
    assert!(!format!("{plan:?}").contains("ARP_SYNTHETIC_PRIVATE_MARKER"));
}

#[test]
fn session_is_bound_to_window_workspace_trust_and_observed_revisions() {
    let mut sessions = SelectionRegistry::default();
    let owner = owner("main");
    let view = view();
    let plan = SelectionPlan::new(b"old\n", b"new\n").unwrap();
    let ids = plan
        .edits()
        .iter()
        .map(|edit| edit.id.clone())
        .collect::<Vec<_>>();
    let token = sessions.create(owner.clone(), view.clone(), plan).unwrap();
    let mut wrong_window = owner.clone();
    wrong_window.window = "other".into();
    assert_eq!(
        sessions.prepare(&token, &wrong_window, &view, &ids),
        Err(SelectionSessionError::Unauthorized)
    );
    let mut wrong_workspace = owner.clone();
    wrong_workspace.workspace =
        serde_json::from_value(serde_json::json!(uuid::Uuid::new_v4())).unwrap();
    assert_eq!(
        sessions.prepare(&token, &wrong_workspace, &view, &ids),
        Err(SelectionSessionError::Unauthorized)
    );
    assert_eq!(
        sessions.prepare(&token, &owner, &view, &ids).unwrap().1,
        b"new\n"
    );
    let mut changed = view.clone();
    changed.index_digest[0] ^= 1;
    assert_eq!(
        sessions.prepare(&token, &owner, &changed, &ids),
        Err(SelectionSessionError::Stale)
    );
    assert_eq!(
        sessions.prepare(&token, &owner, &view, &ids),
        Err(SelectionSessionError::Unauthorized)
    );
    let plan = SelectionPlan::new(b"old\n", b"new\n").unwrap();
    let token = sessions.create(owner.clone(), view.clone(), plan).unwrap();
    let mut revoked = owner.clone();
    revoked.trust_generation += 1;
    assert_eq!(
        sessions.prepare(&token, &revoked, &view, &[]),
        Err(SelectionSessionError::Stale)
    );
    assert_eq!(
        sessions.prepare(&token, &owner, &view, &[]),
        Err(SelectionSessionError::Unauthorized)
    );
}

#[test]
fn confirmed_preview_is_single_use_and_invalid_ids_do_not_consume_it() {
    let mut sessions = SelectionRegistry::default();
    let owner = owner("main");
    let view = view();
    let plan = SelectionPlan::new(b"old\n", b"new\n").unwrap();
    let ids = plan
        .edits()
        .iter()
        .map(|edit| edit.id.clone())
        .collect::<Vec<_>>();
    let token = sessions
        .create_bound(owner.clone(), view.clone(), "file.txt".into(), plan)
        .unwrap();
    assert_eq!(
        sessions.prepare(&token, &owner, &view, &["not-an-id".into()]),
        Err(SelectionSessionError::InvalidSelection(
            SelectionError::InvalidSelection
        ))
    );
    let (invalidated, _) = sessions.prepare(&token, &owner, &view, &ids).unwrap();
    assert_eq!(
        sessions.prepare(&token, &owner, &view, &["not-an-id".into()]),
        Err(SelectionSessionError::InvalidSelection(
            SelectionError::InvalidSelection
        ))
    );
    assert_eq!(
        sessions.take_confirmed_preview(&token, &owner, &view, &invalidated),
        Err(SelectionSessionError::Unauthorized)
    );
    let (old_preview, _) = sessions.prepare(&token, &owner, &view, &ids).unwrap();
    let (preview, text) = sessions.prepare(&token, &owner, &view, &ids).unwrap();
    assert_eq!(text, b"new\n");
    assert_eq!(
        sessions.take_confirmed_preview(&token, &owner, &view, &old_preview),
        Err(SelectionSessionError::Unauthorized)
    );
    let confirmed = sessions
        .take_confirmed_preview(&token, &owner, &view, &preview)
        .unwrap();
    assert!(!format!("{confirmed:?}").contains("new"));
    let (confirmed_owner, confirmed_view, confirmed_path, bytes) = confirmed.into_parts();
    assert_eq!(confirmed_owner, owner);
    assert_eq!(confirmed_view, view);
    assert_eq!(confirmed_path, "file.txt");
    assert_eq!(bytes, b"new\n");
    assert_eq!(
        sessions.take_confirmed_preview(&token, &owner, &view, &preview),
        Err(SelectionSessionError::Unauthorized)
    );
}

#[test]
fn preview_limit_invalidates_previous_confirmation_and_bounds_session_state() {
    let mut sessions = SelectionRegistry::default();
    let owner = owner("main");
    let view = view();
    let plan = SelectionPlan::new(b"old\n", b"new\n").unwrap();
    let ids = plan
        .edits()
        .iter()
        .map(|edit| edit.id.clone())
        .collect::<Vec<_>>();
    let token = sessions
        .create_bound(owner.clone(), view.clone(), "file.txt".into(), plan)
        .unwrap();
    let mut last = String::new();
    for _ in 0..128 {
        last = sessions.prepare(&token, &owner, &view, &ids).unwrap().0;
    }
    assert_eq!(
        sessions.prepare(&token, &owner, &view, &ids),
        Err(SelectionSessionError::LimitExceeded)
    );
    assert_eq!(
        sessions.take_confirmed_preview(&token, &owner, &view, &last),
        Err(SelectionSessionError::Unauthorized)
    );
}

#[test]
fn prepared_preview_cannot_be_confirmed_after_worktree_changes() {
    let mut sessions = SelectionRegistry::default();
    let owner = owner("main");
    let view = view();
    let plan = SelectionPlan::new(b"old\n", b"new\n").unwrap();
    let ids = plan
        .edits()
        .iter()
        .map(|edit| edit.id.clone())
        .collect::<Vec<_>>();
    let token = sessions.create(owner.clone(), view.clone(), plan).unwrap();
    let (preview, _) = sessions.prepare(&token, &owner, &view, &ids).unwrap();
    let mut changed = view.clone();
    changed.worktree_digest[0] ^= 1;
    assert_eq!(
        sessions.take_confirmed_preview(&token, &owner, &changed, &preview),
        Err(SelectionSessionError::Stale)
    );
    assert_eq!(
        sessions.take_confirmed_preview(&token, &owner, &view, &preview),
        Err(SelectionSessionError::Unauthorized)
    );
}

#[test]
fn changes_to_each_part_of_the_view_invalidate_the_session() {
    let mut sessions = SelectionRegistry::default();
    let owner = owner("main");
    let original = view();
    let mut changed_views = Vec::new();
    let mut changed = original.clone();
    changed.repository.1 += 1;
    changed_views.push(changed);
    let mut changed = original.clone();
    changed.git_directory.1 += 1;
    changed_views.push(changed);
    let mut changed = original.clone();
    changed.path_digest[0] ^= 1;
    changed_views.push(changed);
    let mut changed = original.clone();
    changed.file_identity.1 += 1;
    changed_views.push(changed);
    let mut changed = original.clone();
    changed.file_mode ^= 0o111;
    changed_views.push(changed);
    let mut changed = original.clone();
    changed.file_times.2 += 1;
    changed_views.push(changed);
    let mut changed = original.clone();
    changed.head = Some("b".repeat(40));
    changed_views.push(changed);
    let mut changed = original.clone();
    changed.head_reference_digest[0] ^= 1;
    changed_views.push(changed);
    let mut changed = original.clone();
    changed.index_digest[0] ^= 1;
    changed_views.push(changed);
    let mut changed = original.clone();
    changed.worktree_digest[0] ^= 1;
    changed_views.push(changed);
    let mut changed = original.clone();
    changed.source_content_digest[0] ^= 1;
    changed_views.push(changed);
    let mut changed = original.clone();
    changed.target_content_digest[0] ^= 1;
    changed_views.push(changed);
    let mut changed = original.clone();
    changed.policy_digest.as_mut().unwrap()[0] ^= 1;
    changed_views.push(changed);
    let mut changed = original.clone();
    changed.scope = arp_poc::services::git::GitComparisonScope::Staged;
    changed_views.push(changed);
    for changed in changed_views {
        let plan = SelectionPlan::new(b"old\n", b"new\n").unwrap();
        let token = sessions
            .create(owner.clone(), original.clone(), plan)
            .unwrap();
        assert_eq!(
            sessions.prepare(&token, &owner, &changed, &[]),
            Err(SelectionSessionError::Stale)
        );
    }
}

#[test]
fn session_quota_and_workspace_cleanup_are_enforced() {
    let mut sessions = SelectionRegistry::default();
    let owner = owner("main");
    let view = view();
    let mut tokens = Vec::new();
    for _ in 0..4 {
        tokens.push(
            sessions
                .create(
                    owner.clone(),
                    view.clone(),
                    SelectionPlan::new(b"a", b"b").unwrap(),
                )
                .unwrap(),
        );
    }
    assert_eq!(
        sessions.create(
            owner.clone(),
            view.clone(),
            SelectionPlan::new(b"a", b"b").unwrap()
        ),
        Err(SelectionSessionError::LimitExceeded)
    );
    sessions.forget_workspace(owner.workspace);
    assert_eq!(
        sessions.prepare(&tokens[0], &owner, &view, &[]),
        Err(SelectionSessionError::Unauthorized)
    );
    assert!(
        sessions
            .create(owner, view, SelectionPlan::new(b"a", b"b").unwrap())
            .is_ok()
    );
}

#[test]
fn discarding_one_session_preserves_other_sessions_and_rejects_another_window() {
    let mut sessions = SelectionRegistry::default();
    let owner = owner("main");
    let view = view();
    let first = sessions
        .create(
            owner.clone(),
            view.clone(),
            SelectionPlan::new(b"a", b"b").unwrap(),
        )
        .unwrap();
    let plan = SelectionPlan::new(b"old\n", b"new\n").unwrap();
    let ids = plan
        .edits()
        .iter()
        .map(|edit| edit.id.clone())
        .collect::<Vec<_>>();
    let second = sessions.create(owner.clone(), view.clone(), plan).unwrap();
    let mut wrong = owner.clone();
    wrong.window = "other".into();
    assert_eq!(
        sessions.discard(&first, &wrong),
        Err(SelectionSessionError::Unauthorized)
    );
    sessions.discard(&first, &owner).unwrap();
    sessions.discard(&first, &owner).unwrap();
    assert_eq!(
        sessions.prepare(&second, &owner, &view, &ids).unwrap().1,
        b"new\n"
    );
}

#[test]
fn bound_session_keeps_backend_path_and_rejects_invalid_or_mismatched_paths() {
    let mut sessions = SelectionRegistry::default();
    let owner = owner("main");
    let mut view = view();
    view.path_digest = Sha256::digest(b"file.txt").into();
    let token = sessions
        .create_bound(
            owner.clone(),
            view.clone(),
            "file.txt".into(),
            SelectionPlan::new(b"a", b"b").unwrap(),
        )
        .unwrap();
    assert_eq!(
        sessions.begin_preview(&token, &owner).unwrap(),
        (
            "file.txt".into(),
            arp_poc::services::git::GitComparisonScope::Unstaged
        )
    );
    let mut wrong = owner.clone();
    wrong.window = "other".into();
    assert_eq!(
        sessions.begin_preview(&token, &wrong),
        Err(SelectionSessionError::Unauthorized)
    );
    for invalid in ["../outside", "/outside", ".git/config", "other.txt"] {
        assert_eq!(
            sessions.create_bound(
                owner.clone(),
                view.clone(),
                invalid.into(),
                SelectionPlan::new(b"a", b"b").unwrap()
            ),
            Err(SelectionSessionError::InvalidView)
        );
    }
}

#[test]
fn beginning_another_preview_invalidates_the_previous_confirmation() {
    let mut sessions = SelectionRegistry::default();
    let owner = owner("main");
    let view = view();
    let plan = SelectionPlan::new(b"old\n", b"new\n").unwrap();
    let ids = plan
        .edits()
        .iter()
        .map(|edit| edit.id.clone())
        .collect::<Vec<_>>();
    let token = sessions
        .create_bound(owner.clone(), view.clone(), "file.txt".into(), plan)
        .unwrap();
    let (previous, _) = sessions.prepare(&token, &owner, &view, &ids).unwrap();
    sessions.begin_preview(&token, &owner).unwrap();
    assert_eq!(
        sessions.take_confirmed_preview(&token, &owner, &view, &previous),
        Err(SelectionSessionError::Unauthorized)
    );
}

#[test]
fn wrong_window_cannot_invalidate_the_owners_prepared_preview() {
    let mut sessions = SelectionRegistry::default();
    let owner = owner("main");
    let view = view();
    let plan = SelectionPlan::new(b"old\n", b"new\n").unwrap();
    let ids = plan
        .edits()
        .iter()
        .map(|edit| edit.id.clone())
        .collect::<Vec<_>>();
    let token = sessions
        .create_bound(owner.clone(), view.clone(), "file.txt".into(), plan)
        .unwrap();
    let (preview, _) = sessions.prepare(&token, &owner, &view, &ids).unwrap();
    let mut other = owner.clone();
    other.window = "other".into();
    assert_eq!(
        sessions.begin_preview(&token, &other),
        Err(SelectionSessionError::Unauthorized)
    );
    assert!(
        sessions
            .take_confirmed_preview(&token, &owner, &view, &preview)
            .is_ok()
    );
}

#[test]
fn registry_has_a_global_session_limit() {
    let mut sessions = SelectionRegistry::default();
    let view = view();
    let mut owners = Vec::new();
    for _ in 0..16 {
        let item = owner("main");
        sessions
            .create(
                item.clone(),
                view.clone(),
                SelectionPlan::new(b"a", b"b").unwrap(),
            )
            .unwrap();
        owners.push(item);
    }
    let extra = owner("main");
    assert_eq!(
        sessions.create(
            extra.clone(),
            view.clone(),
            SelectionPlan::new(b"a", b"b").unwrap()
        ),
        Err(SelectionSessionError::LimitExceeded)
    );
    sessions.forget_workspace(owners[0].workspace);
    assert!(
        sessions
            .create(extra, view, SelectionPlan::new(b"a", b"b").unwrap())
            .is_ok()
    );
}

#[test]
fn session_rejects_unborn_or_malformed_head_and_unsupported_file_mode() {
    let mut sessions = SelectionRegistry::default();
    let owner = owner("main");
    let mut invalid = view();
    invalid.head = None;
    assert_eq!(
        sessions.create(
            owner.clone(),
            invalid,
            SelectionPlan::new(b"a", b"b").unwrap()
        ),
        Err(SelectionSessionError::InvalidView)
    );
    let mut invalid = view();
    invalid.head = Some("not-an-object-id".into());
    assert_eq!(
        sessions.create(
            owner.clone(),
            invalid,
            SelectionPlan::new(b"a", b"b").unwrap()
        ),
        Err(SelectionSessionError::InvalidView)
    );
    let mut invalid = view();
    invalid.file_mode = 0o120000;
    assert_eq!(
        sessions.create(owner, invalid, SelectionPlan::new(b"a", b"b").unwrap()),
        Err(SelectionSessionError::InvalidView)
    );
}

#[test]
fn unverified_attributes_allow_preview_but_never_confirmation() {
    let mut sessions = SelectionRegistry::default();
    let owner = owner("main");
    let mut view = view();
    view.policy_digest = None;
    let plan = SelectionPlan::new(b"old\n", b"new\n").unwrap();
    let ids = plan
        .edits()
        .iter()
        .map(|edit| edit.id.clone())
        .collect::<Vec<_>>();
    let token = sessions.create(owner.clone(), view.clone(), plan).unwrap();
    let (preview, bytes) = sessions.prepare(&token, &owner, &view, &ids).unwrap();
    assert_eq!(bytes, b"new\n");
    assert_eq!(
        sessions.take_confirmed_preview(&token, &owner, &view, &preview),
        Err(SelectionSessionError::UnverifiedPolicy)
    );
}

#[test]
fn unbound_session_cannot_confirm_even_with_a_verified_policy() {
    let mut sessions = SelectionRegistry::default();
    let owner = owner("main");
    let view = view();
    let plan = SelectionPlan::new(b"old\n", b"new\n").unwrap();
    let ids = plan
        .edits()
        .iter()
        .map(|edit| edit.id.clone())
        .collect::<Vec<_>>();
    let token = sessions.create(owner.clone(), view.clone(), plan).unwrap();
    let (preview, _) = sessions.prepare(&token, &owner, &view, &ids).unwrap();
    assert_eq!(
        sessions.take_confirmed_preview(&token, &owner, &view, &preview),
        Err(SelectionSessionError::UnboundTarget)
    );
}

#[test]
fn identical_text_does_not_create_a_selection_session() {
    let mut sessions = SelectionRegistry::default();
    let plan = SelectionPlan::new(b"same\n", b"same\n").unwrap();
    assert_eq!(
        sessions.create(owner("main"), view(), plan),
        Err(SelectionSessionError::InvalidSelection(
            SelectionError::InvalidSelection
        ))
    );
}

#[test]
fn selecting_all_changes_reproduces_target_for_varied_texts() {
    let examples: &[&[u8]] = &[
        b"",
        b"no-newline",
        b"no-newline\n",
        b"a\nb\na\n",
        b"a\na\nb\n",
        b"\xef\xbb\xbfa\r\nb\r\n",
        "á\nβ".as_bytes(),
    ];
    for source in examples {
        for target in examples {
            if source.starts_with(b"\xef\xbb\xbf") != target.starts_with(b"\xef\xbb\xbf") {
                assert_eq!(
                    SelectionPlan::new(source, target).unwrap_err(),
                    SelectionError::UnsupportedText
                );
                continue;
            }
            let plan = SelectionPlan::new(source, target).unwrap();
            let ids: Vec<_> = plan.edits().iter().map(|edit| edit.id.clone()).collect();
            if ids.is_empty() {
                assert_eq!(source, target);
            } else {
                assert_eq!(&plan.preview(&ids).unwrap(), target);
            }
        }
    }
}

#[test]
fn preview_keeps_fixture_index_worktree_and_other_staged_entries_unchanged() {
    use std::{fs, path::PathBuf, process::Command};

    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).expect("remove disposable Git fixture");
        }
    }
    let fixture =
        Fixture(std::env::temp_dir().join(format!("arp-selection-{}", uuid::Uuid::new_v4())));
    fs::create_dir(&fixture.0).unwrap();
    let git = |args: &[&str]| {
        let output = Command::new("/usr/bin/git")
            .args(args)
            .current_dir(&fixture.0)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", &fixture.0)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_ATTR_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "ArP fixture")
            .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
            .env("GIT_COMMITTER_NAME", "ArP fixture")
            .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
            .output()
            .unwrap();
        assert!(output.status.success(), "fixture Git command failed");
        output.stdout
    };
    git(&["init", "--initial-branch=main", "--template="]);
    let file = fixture.0.join("file.txt");
    let other = fixture.0.join("other.txt");
    fs::write(&file, b"one\nmiddle\nthree\n").unwrap();
    fs::write(&other, b"base\n").unwrap();
    git(&["add", "file.txt", "other.txt"]);
    git(&["commit", "-m", "fixture"]);
    fs::write(&file, b"one\nstaged\nthree\n").unwrap();
    fs::write(&other, b"other staged\n").unwrap();
    git(&["add", "file.txt", "other.txt"]);
    let staged = git(&["show", ":file.txt"]);
    let other_staged = git(&["show", ":other.txt"]);
    let index = fs::read(fixture.0.join(".git/index")).unwrap();
    fs::write(&file, b"ONE\nstaged\nTHREE\n").unwrap();
    let worktree = fs::read(&file).unwrap();
    let plan = SelectionPlan::new(&staged, &worktree).unwrap();
    let remove = selected(&plan, EditKind::Remove, "one\n");
    let add = selected(&plan, EditKind::Add, "ONE\n");
    assert_eq!(
        plan.preview(&[remove, add]).unwrap(),
        b"ONE\nstaged\nthree\n"
    );
    assert_eq!(fs::read(fixture.0.join(".git/index")).unwrap(), index);
    assert_eq!(fs::read(file).unwrap(), worktree);
    assert_eq!(git(&["show", ":file.txt"]), staged);
    assert_eq!(git(&["show", ":other.txt"]), other_staged);
    let attributes = [
        "check-attr",
        "-z",
        "filter",
        "text",
        "eol",
        "working-tree-encoding",
        "ident",
        "crlf",
        "--",
        "file.txt",
    ];
    assert!(inspect_attribute_report("file.txt", &git(&attributes)).is_ok());
    fs::write(
        fixture.0.join(".gitattributes"),
        b"file.txt filter=fixture\n",
    )
    .unwrap();
    assert_eq!(
        inspect_attribute_report("file.txt", &git(&attributes)),
        Err(SelectionError::UnsupportedAttributes)
    );
    assert_eq!(fs::read(fixture.0.join(".git/index")).unwrap(), index);
}
#[test]
fn prepared_index_verification_rejects_changes_to_other_entries() {
    use arp_poc::services::git_selection::verify_prepared_index_entries;
    let a = "a".repeat(40);
    let b = "b".repeat(40);
    let c = "c".repeat(40);
    let before = format!("100644 {a} 0\tfile\0100644 {c} 0\tother\0");
    let after = format!("100644 {b} 0\tfile\0100644 {c} 0\tother\0");
    assert!(
        verify_prepared_index_entries(before.as_bytes(), after.as_bytes(), b"file", b.as_bytes())
            .is_ok()
    );
    let duplicate = format!("{after}100644 {c} 0\tother\0");
    assert!(
        verify_prepared_index_entries(
            before.as_bytes(),
            duplicate.as_bytes(),
            b"file",
            b.as_bytes()
        )
        .is_err()
    );
    let unmerged = format!("100644 {b} 1\tfile\0100644 {c} 0\tother\0");
    assert!(
        verify_prepared_index_entries(
            before.as_bytes(),
            unmerged.as_bytes(),
            b"file",
            b.as_bytes()
        )
        .is_err()
    );
    let big = vec![b' '; 4 * 1024 * 1024 + 1];
    assert!(verify_prepared_index_entries(before.as_bytes(), &big, b"file", b.as_bytes()).is_err());
    let altered = format!("100644 {b} 0\tfile\0100644 {a} 0\tother\0");
    assert!(
        verify_prepared_index_entries(before.as_bytes(), altered.as_bytes(), b"file", b.as_bytes())
            .is_err()
    );
    assert!(
        verify_prepared_index_entries(
            before.as_bytes(),
            &after.as_bytes()[..after.len() - 1],
            b"file",
            b.as_bytes()
        )
        .is_err()
    );
    assert!(
        verify_prepared_index_entries(before.as_bytes(), after.as_bytes(), b"file", a.as_bytes())
            .is_err()
    );
}

#[test]
fn prepared_index_verification_accepts_git_reports_with_unusual_paths() {
    use arp_poc::services::git_selection::verify_prepared_index_entries;
    use std::{fs, path::PathBuf, process::Command};
    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
    let fixture =
        Fixture(std::env::temp_dir().join(format!("arp-index-report-{}", uuid::Uuid::new_v4())));
    fs::create_dir(&fixture.0).unwrap();
    let git = |args: &[&str], private: bool| {
        let mut command = Command::new("/usr/bin/git");
        command
            .args(args)
            .current_dir(&fixture.0)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", &fixture.0)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null");
        if private {
            command.env("GIT_INDEX_FILE", fixture.0.join("private-index"));
        }
        let result = command.output().unwrap();
        assert!(result.status.success());
        result.stdout
    };
    git(&["init", "--template="], false);
    fs::write(fixture.0.join("file"), b"old\n").unwrap();
    fs::write(fixture.0.join("other\nname"), b"other\n").unwrap();
    git(&["add", "--", "file", "other\nname"], false);
    let original = fs::read(fixture.0.join(".git/index")).unwrap();
    fs::write(fixture.0.join("private-index"), &original).unwrap();
    let before = git(&["ls-files", "--stage", "-z"], true);
    fs::write(fixture.0.join("file"), b"new\n").unwrap();
    git(&["add", "--", "file"], true);
    let oid = git(&["rev-parse", ":file"], true);
    let after = git(&["ls-files", "--stage", "-z"], true);
    assert!(verify_prepared_index_entries(&before, &after, b"file", oid.trim_ascii()).is_ok());
    assert_eq!(fs::read(fixture.0.join(".git/index")).unwrap(), original);
}
