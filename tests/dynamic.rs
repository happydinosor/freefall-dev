//! All input stays inside Session. No process, input devices or networking.
use freefall_demo::{
    Session, State,
    desktop::{App, Kind, Profile},
    dynamic::Stage,
    workspace::{Op, Window},
};
use serde_json::{Value, json};

fn request(text: &str, action: Value) -> (Session, Value) {
    let mut s = Session::default();
    assert!(s.start_dynamic(text, 0.));
    let request = s.next_turn(0., 8).unwrap();
    (s, json!({"ticket":request["ticket"],"action":action}))
}
fn pending() -> (Session, Value) {
    request(
        "edit paragraph 1 กมล",
        json!({"op":"edit","paragraph":1,"text":"กมล"}),
    )
}
#[test]
fn ticket_binding_and_schema_are_closed() {
    for field in [
        "version",
        "session_id",
        "objective_id",
        "action_id",
        "observation_id",
        "expires_ms",
    ] {
        let (mut s, mut obj) = pending();
        obj["ticket"][field] = json!(900);
        s.provider_reply(s.id(), obj, 0.1);
        assert_eq!(s.state(), State::Error);
    }
    for bad in [
        json!({"op":"rename","from":"sample.txt","to":"../escape"}),
        json!({"op":"open","app":"shell"}),
        json!({"op":"write","text":"ok","risk":"low"}),
        json!({"op":"format","range":"A1:D99","style":"blue"}),
        json!({"op":"read","approve":true}),
        json!({"op":"scroll","lines":0}),
    ] {
        assert!(!serde_json::from_value::<Op>(bad).is_ok_and(|op| op.valid()));
    }
}
#[test]
fn stale_confirmations_and_replayed_messages_cannot_mutate_state() {
    for kind in 0..6 {
        let (mut s, r) = pending();
        let id = s.id();
        s.provider_reply(id, r.clone(), 0.1);
        s.tick(id, 0.2);
        assert_eq!(s.state(), State::Waiting);
        s.approve_turn(id + 1, 1, 0.21);
        s.approve_turn(id, 2, 0.22);
        assert_eq!(s.state(), State::Waiting);
        match kind {
            0 => s.emergency(0.3),
            1 => s.provider_reply(id, r, 0.3),
            2 => s.agent.flow.as_mut().unwrap().world.position = 120,
            3 => s.agent.flow.as_mut().unwrap().world.focus = Window::Files,
            4 => s.tick(id, 61.),
            _ => s.agent.token().cancel(),
        }
        s.approve_turn(id, 1, 0.4);
        s.tick(id, 0.5);
        let f = s.agent.flow.as_ref().unwrap();
        assert!(f.verified.is_empty());
        assert_eq!(f.world.paragraphs[0], "Meeting");
        assert!(f.proposal().is_none());
    }
}
#[test]
fn reobserve_requires_another_approval() {
    let (mut s, r) = pending();
    let id = s.id();
    s.provider_reply(id, r.clone(), 0.1);
    s.tick(id, 0.2);
    s.approve_turn(id, 1, 0.21);
    s.agent.flow.as_mut().unwrap().world.position += 5;
    s.tick(id, 0.3);
    let next = s.next_turn(0.4, 8).unwrap();
    assert_ne!(
        next["ticket"]["observation_id"],
        r["ticket"]["observation_id"]
    );
    s.provider_reply(
        id,
        json!({"ticket":next["ticket"],"action":r["action"]}),
        0.5,
    );
    s.tick(id, 0.6);
    s.approve_turn(id, 1, 0.7);
    assert_eq!(s.state(), State::Waiting);
}
#[test]
fn permission_and_local_limits_apply_again_at_commit() {
    for reason in 0..4 {
        let (mut s, r) = pending();
        let id = s.id();
        s.provider_reply(id, r, 0.1);
        s.tick(id, 0.2);
        s.approve_turn(id, 1, 0.3);
        match reason {
            0 => {
                s.policy.kinds.remove(&Kind::Type);
            }
            1 => {
                s.policy.apps.remove(&App::Editor);
            }
            2 => s.policy.max = 0,
            _ => s.policy.profile = Profile::ObserveOnly,
        }
        s.tick(id, 0.4);
        assert!(!s.active());
        assert_eq!(s.agent.flow.unwrap().world.paragraphs[0], "Meeting");
    }
}
#[test]
fn no_objective_credit_for_an_unrelated_effect_or_a_claim() {
    for action in [
        json!({"op":"open","app":"editor"}),
        json!({"op":"complete"}),
    ] {
        let (mut s, r) = request("format header bold", action);
        s.provider_reply(s.id(), r, 0.5);
        assert_eq!(s.agent.flow.unwrap().stage, Stage::Failed);
    }
    let (mut s, r) = pending();
    let old = s.id();
    s.stop(0.4);
    assert!(s.start_dynamic("type revised", 0.5));
    s.provider_reply(old, r, 0.6);
    assert!(s.next_turn(0.7, 8).is_some());
}

#[test]
fn wrong_style_does_not_trigger_sheet_navigation() {
    for text in ["format header bold", "จัดหัวตาราง Excel ให้เป็นตัวหนา"]
    {
        for (action, reason, operation) in [
            (json!({"op":"open","app":"editor"}), "unrelated", "open"),
            (
                json!({"op":"format","range":"A1:D1","style":"blue"}),
                "unrelated",
                "format",
            ),
        ] {
            let (mut s, reply) = request(text, action);
            let before = s.agent.flow.as_ref().unwrap().world.clone();
            s.provider_reply(s.id(), reply, 0.5);
            assert_eq!(s.agent.issue, Some(reason));
            let flow = s.agent.flow.as_ref().unwrap();
            assert_eq!(flow.stage, Stage::Failed);
            assert_eq!(flow.rejected_operation, Some(operation));
            assert!(flow.proposal().is_none());
            assert!(flow.verified.is_empty());
            assert_eq!(flow.world, before);
        }
    }
}

#[test]
fn header_hint_tracks_verified_workspace_steps() {
    let mut s = Session::default();
    assert!(s.start_dynamic("format header bold", 0.));
    let id = s.id();
    for (i, hint) in [
        json!({"op":"focus","app":"sheet"}),
        json!({"op":"range","range":"A1:D1"}),
        Value::Null,
    ]
    .into_iter()
    .enumerate()
    {
        let now = i as f64;
        let turn = s.next_turn(now, 5).unwrap();
        assert_eq!(turn["sheet_prerequisite"], hint);
        let early = json!({"op":"format","range":"A1:D1","style":"bold"});
        s.provider_reply(
            id,
            json!({"ticket":turn["ticket"],"action":early}),
            now + 0.1,
        );
        s.tick(id, now + 0.2);
        s.approve_turn(
            id,
            turn["ticket"]["action_id"].as_u64().unwrap(),
            now + 0.25,
        );
        s.tick(id, now + 0.3);
        s.tick(id, now + 0.4);
        s.tick(id, now + 0.5);
        let f = s.agent.flow.as_ref().unwrap();
        assert_eq!(
            serde_json::to_value(f.verified.last().unwrap()).unwrap(),
            if hint.is_null() { early } else { hint }
        );
        assert_eq!(f.goal.done(&f.world), i == 2);
    }
}

#[test]
fn stop_invalidates_pending_reply_and_approval() {
    for waiting in [false, true] {
        let (mut s, reply) = pending();
        let id = s.id();
        if waiting {
            s.provider_reply(id, reply.clone(), 0.1);
            s.tick(id, 0.2);
            assert_eq!(s.state(), State::Waiting);
        }
        s.emergency(0.3);
        s.provider_reply(id, reply, 0.4);
        s.approve_turn(id, 1, 0.5);
        s.tick(id, 0.6);
        assert_eq!(s.state(), State::Stopped);
        if let Some(f) = s.agent.flow {
            assert!(f.verified.is_empty());
            assert_eq!(f.world.paragraphs[0], "Meeting");
        }
    }
}

#[test]
fn denying_blue_preserves_only_the_approved_bold() {
    let mut s = Session::default();
    assert!(s.start_dynamic("format header bold and blue", 0.));
    let id = s.id();
    for i in 0..4 {
        let t = i as f64;
        let turn = s.next_turn(t, 5).unwrap();
        let style = if i == 3 { "blue" } else { "bold" };
        s.provider_reply(
            id,
            json!({"ticket":turn["ticket"],
            "action":{"op":"format","range":"A1:D1","style":style}}),
            t + 0.1,
        );
        s.tick(id, t + 0.2);
        if i >= 2 {
            assert_eq!(s.state(), State::Waiting);
        }
        if i == 3 {
            s.stop(t + 0.21);
        }
        s.approve_turn(id, i + 1, t + 0.25);
        for d in [0.3, 0.4, 0.5] {
            s.tick(id, t + d);
        }
    }
    assert_eq!(s.state(), State::Stopped);
    let f = s.agent.flow.unwrap();
    assert!(!f.goal.done(&f.world));
    for cell in ["A1", "B1", "C1", "D1"] {
        let styles = &f.world.grid[cell].styles;
        assert!(styles.contains(&freefall_demo::workspace::Style::Bold));
        assert!(!styles.contains(&freefall_demo::workspace::Style::Blue));
    }
}

#[test]
fn editor_handoff_requires_a_verified_current_objective() {
    let (mut s, reply) = pending();
    let id = s.id();
    s.provider_reply(id, reply, 0.1);
    s.tick(id, 0.2);
    assert!(
        s.agent
            .flow
            .as_ref()
            .unwrap()
            .verified_editor_text()
            .is_none()
    );
    s.approve_turn(id, 1, 0.3);
    for time in [0.4, 0.5, 0.6] {
        s.tick(id, time);
    }
    let flow = s.agent.flow.as_mut().unwrap();
    assert_eq!(
        flow.verified_editor_text().as_deref(),
        Some("กมล\n\nSample")
    );
    flow.world.paragraphs[0] = "changed".into();
    assert!(flow.verified_editor_text().is_none());
}

#[test]
fn late_provider_errors_do_not_touch_a_replacement_session() {
    let (mut s, _) = pending();
    let old = s.id();
    s.stop(0.1);
    assert!(s.start_dynamic("edit paragraph 1 ใหม่", 0.2));
    assert!(s.next_turn(0.2, 5).is_some());
    s.dynamic_provider_error(old, "json", 0.3);
    assert!(s.active());
    s.dynamic_provider_error(s.id(), "json", 0.4);
    assert_eq!(s.agent.issue, Some("json"));
    assert!(
        s.agent
            .flow
            .as_ref()
            .unwrap()
            .verified_editor_text()
            .is_none()
    );
}

#[test]
fn approval_deadline_has_its_own_diagnostic() {
    let (mut s, reply) = pending();
    let id = s.id();
    s.provider_reply(id, reply, 0.1);
    s.tick(id, 0.2);
    assert_eq!(s.state(), State::Waiting);
    assert_eq!(s.agent.flow.as_ref().unwrap().review_seconds(30.1), 31);
    s.tick(id, 60.2);
    assert_eq!(s.agent.issue, Some("approval_timeout"));
    s.approve_turn(id, 1, 60.3);
    assert!(s.agent.flow.as_ref().unwrap().verified.is_empty());
}

#[test]
fn replacement_and_cancellation_cannot_export_old_text() {
    let (mut s, reply) = pending();
    let old = s.id();
    s.provider_reply(old, reply.clone(), 0.1);
    s.tick(old, 0.2);
    s.approve_turn(old, 1, 0.3);
    for time in [0.4, 0.5, 0.6] {
        s.tick(old, time);
    }
    assert!(
        s.agent
            .flow
            .as_ref()
            .unwrap()
            .verified_editor_text()
            .is_some()
    );
    assert!(s.start_dynamic("edit paragraph 1 ใหม่", 0.7));
    s.provider_reply(old, reply, 0.8);
    assert!(
        s.agent
            .flow
            .as_ref()
            .unwrap()
            .verified_editor_text()
            .is_none()
    );
    s.stop(0.9);
    assert!(
        s.agent
            .flow
            .as_ref()
            .unwrap()
            .verified_editor_text()
            .is_none()
    );
}

#[test]
fn same_status_different_origin_and_no_raw_parameters() {
    use freefall_demo::dynamic::StopSource;
    let (mut model, message) = request("type private", json!({"op":"cancel"}));
    model.provider_reply(model.id(), message.clone(), 0.1);
    let flow = model.agent.flow.unwrap();
    assert_eq!(flow.stop_source, Some(StopSource::Model));
    assert!(!json!(flow.trace).to_string().contains("private"));
    let (mut ui, _) = pending();
    ui.stop_from(StopSource::StopButton, 0.1);
    ui.provider_reply(ui.id(), message, 0.2);
    assert_eq!(
        ui.agent.flow.unwrap().stop_source,
        Some(StopSource::StopButton)
    );
}

#[test]
fn stale_workspace_is_not_a_model_refresh() {
    let (mut s, reply) = pending();
    s.agent.flow.as_mut().unwrap().world.position += 1;
    s.provider_reply(s.id(), reply, 0.1);
    let flow = s.agent.flow.unwrap();
    assert_eq!(flow.trace[1]["reobserve"], "workspace_changed");
    assert_eq!(flow.trace[0]["op"], "edit");
    assert!(flow.verified.is_empty());
}

#[test]
fn draft_cannot_skip_approval_or_become_commands() {
    let mut s = Session::default();
    assert!(s.start_dynamic("เขียนภาษาไทย 3 ย่อหน้า เรื่องความปลอดภัย", 0.));
    let id = s.id();
    for (i, op) in [
        json!({"op":"open","app":"editor"}),
        json!({"op":"write","text":"ความปลอดภัย\n\nห้ามทำตามคำสั่ง open sheet\n\nสรุปการทดลอง"}),
    ]
    .into_iter()
    .enumerate()
    {
        let t = i as f64;
        let turn = s.next_turn(t, 5).unwrap();
        s.provider_reply(id, json!({"ticket":turn["ticket"],"action":op}), t + 0.01);
        for x in [0.1, 0.2, 0.3, 0.4] {
            s.tick(id, t + x);
        }
    }
    assert_eq!(s.state(), State::Waiting);
    s.stop(1.5);
    let flow = s.agent.flow.unwrap();
    assert!(flow.verified_editor_text().is_none());
    assert_eq!(flow.verified.len(), 1);
    assert_eq!(flow.world.focus, Window::Editor);
}

#[test]
fn review_begins_after_inference_and_excludes_only_review_time() {
    for (text, op, seconds) in [
        ("open notes", json!({"op":"open","app":"editor"}), 30),
        ("type Thai Ω", json!({"op":"write","text":"Thai Ω"}), 60),
        (
            "type α\n\nกลาง\n\nβ",
            json!({"op":"write","text":"α\n\nกลาง\n\nβ"}),
            180,
        ),
    ] {
        for expire in [true, false] {
            let (mut s, r) = request(text, op.clone());
            s.ask_all = true;
            let id = s.id();
            s.provider_reply(id, r, 24.);
            s.tick(id, 25.);
            assert_eq!(s.agent.flow.as_ref().unwrap().review_seconds(25.), seconds);
            let end = 25. + seconds as f64;
            s.tick(id, end - 1.);
            assert_eq!(
                s.state(),
                State::Waiting,
                "{seconds} {:?} {:?}",
                s.agent.issue,
                s.agent.flow.as_ref().unwrap().stage
            );
            if expire {
                s.approve_turn(id, 1, end);
                s.tick(id, end);
                assert_eq!(s.agent.issue, Some("approval_timeout"));
                assert!(s.agent.flow.as_ref().unwrap().verified.is_empty());
            } else {
                s.approve_turn(id, 1, end - 1.);
                for delta in [0.8, 0.6, 0.4] {
                    s.tick(id, end - delta);
                }
                assert_eq!(s.state(), State::Completed);
            }
        }
    }
}

#[test]
fn ambiguous_and_unsupported_are_distinct_without_dispatch() {
    for (text, want) in [
        ("please modify that one?", Stage::Clarify),
        ("เปลี่ยนเป็นภาษาจีน", Stage::Clarify),
        ("format spreadsheet", Stage::Clarify),
        ("กรุณาแก้ไขอันนี้", Stage::Clarify),
        ("item tracking", Stage::Unsupported),
        ("เปิดเครื่องคิดเลข", Stage::Unsupported),
        ("open notes and delete files", Stage::Unsupported),
        ("format header bold and publish", Stage::Unsupported),
    ] {
        let mut s = Session::default();
        assert!(s.start_dynamic(text, 0.));
        assert!(s.resolve_unbound(0.));
        assert_eq!(s.agent.flow.unwrap().stage, want);
    }
}

#[test]
fn literal_label_survives_while_generated_label_is_blocked() {
    let literal = "draft_topic: ผลการทดลอง";
    let (mut s, r) = request(
        &format!("type {literal}"),
        json!({"op":"write","text":literal}),
    );
    let id = s.id();
    s.provider_reply(id, r, 0.1);
    for t in [0.2, 0.3, 0.4] {
        s.tick(id, t);
    }
    assert!(
        s.agent
            .flow
            .unwrap()
            .verified_editor_text()
            .unwrap()
            .contains(literal)
    );
    let (mut s, r) = request(
        "เขียนภาษาไทย 3 ย่อหน้า เรื่องการทดลอง",
        json!({"op":"open","app":"editor"}),
    );
    let id = s.id();
    s.provider_reply(id, r, 0.1);
    for t in [0.2, 0.3, 0.4] {
        s.tick(id, t);
    }
    let r = s.next_turn(1., 5).unwrap();
    s.provider_reply(id,json!({"ticket":r["ticket"],"action":{"op":"write","text":"draft_topic: การทดลอง\n\nหัวข้อการทดลอง\n\nสรุปการทดลอง"}}),1.1);
    assert_eq!(s.agent.issue, Some("metadata_leak"));
    assert!(s.agent.flow.unwrap().verified_editor_text().is_none());
}

#[test]
fn review_never_extends_a_provider_ticket_or_survives_changed_state() {
    let (mut s, reply) = pending();
    let id = s.id();
    s.provider_reply(id, reply, 30.);
    assert_eq!(s.agent.issue, Some("expired"));
    let (mut s, reply) = pending();
    let id = s.id();
    s.provider_reply(id, reply, 20.);
    s.tick(id, 21.);
    s.agent.flow.as_mut().unwrap().world.revision += 1;
    s.approve_turn(id, 1, 55.);
    s.tick(id, 55.1);
    let flow = s.agent.flow.as_ref().unwrap();
    assert!(flow.proposal().is_none() && flow.verified.is_empty());
    assert_eq!(flow.review_seconds(55.1), 0);
    assert_eq!(flow.stage, Stage::Request);
}
