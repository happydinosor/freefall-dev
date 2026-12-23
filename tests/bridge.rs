use freefall_demo::{Preview, Session, State, link::Link};
use serde_json::{Value, json};
use std::time::Duration;
fn read(link: &Link, kind: &str) -> Value {
    for _ in 0..180 {
        let v = link
            .rx
            .recv_timeout(Duration::from_secs(20))
            .expect("brain timeout");
        if v["type"] == kind {
            return v;
        }
        assert_ne!(
            v["type"], "offline",
            "install requirements.txt with Python 3.12 and check port 18765"
        );
        assert_ne!(v["type"], "error", "fixture failed");
    }
    panic!("expected event missing")
}
fn request(id: u64) -> Value {
    json!({"type":"input.text.append","id":id,"data":{"text":"ส่ง Hello","op":"run","profiles":[{"name":"Fixture","url":""},{"name":"Fixture","url":""}],"local":true,"fixture":3}})
}
#[test]
fn start_stream_cancel_shutdown_and_restart() {
    for attempt in 0..2 {
        let link = Link::default();
        read(&link, "pong");
        if attempt == 0 {
            link.tx.send(request(1)).unwrap();
            read(&link, "delta");
            link.emergency();
            read(&link, "offline");
            link.tx.send(json!({"type":"retry"})).unwrap();
            read(&link, "pong");
            // Close just the transport. The supervisor must recover without replay.
            link.tx.send(json!({"type":"shutdown"})).unwrap();
            read(&link, "offline");
            link.tx.send(json!({"type":"retry"})).unwrap();
            read(&link, "pong");
        }
        if attempt == 0 {
            link.tx.send(json!({"type":"voice.start","id":11,"data":{"op":"listen","engine":"fixture","source":"tone","language":"th","interval":0.3}})).unwrap();
            let partial = read(&link, "voice.partial");
            assert_eq!(partial["session"], "voice-11");
            assert!(partial["ts"].is_number());
            let transcript = read(&link, "voice.final");
            assert_eq!(transcript["data"]["text"], "ฟรีฟอล เปิดโน้ต");
            read(&link, "voice.done");
            // Explicit review boundary. Only the accepted fixture final is routed.
            let text = transcript["data"]["text"].as_str().unwrap();
            let mut task = request(12);
            task["data"]["text"] = json!(text);
            task["data"]["multi"] = json!(true);
            task["data"]["limits"] = json!({"session":2,"interval":100,"requests":3,"usd":0});
            link.tx.send(task).unwrap();
            let result = read(&link, "preview");
            assert_eq!(result["id"], 12);
            let mut agent = Session::default();
            assert!(agent.start_agent(text, 0.));
            agent.reply(1, Some("planning"), 0.1);
            let actions: Vec<String> =
                serde_json::from_value(result["data"]["actions"].clone()).unwrap();
            agent.plan(1, None, &actions, 0.2);
            for i in 1..40 {
                agent.tick(1, f64::from(i) * 0.25)
            }
            assert_eq!(agent.finished, [Preview::Notes, Preview::Greeting]);
            assert_eq!(agent.state(), State::Waiting);
            agent.emergency(10.);
            agent.confirm(1, 1, 11.);
            assert_eq!(agent.state(), State::Stopped);
            assert!(agent.engine.pending().is_none());
        }
        link.tx.send(request(13)).unwrap();
        read(&link, "delta");
        link.tx
            .send(json!({"type":"cancel","id":13,"data":{}}))
            .unwrap();
        link.tx.send(request(14)).unwrap();
        let reply = read(&link, "preview");
        assert_eq!(reply["id"], 14);
        let mut s = Session::default();
        s.start_ai(0.);
        s.reply(1, Some("planning"), 1.);
        s.reply(1, reply["data"]["action"].as_str(), 2.);
        assert_eq!(s.state(), State::Waiting);
        s.confirm(1, 1, 3.);
        s.tick(1, 5.);
        assert_eq!(s.desktop(), Some(Preview::Draft));
    }
}
#[test]
fn stale_or_invalid_ai_never_dispatches() {
    let mut s = Session::default();
    s.start_ai(0.);
    s.stop(1.);
    s.start_ai(2.);
    s.reply(1, Some("open:notes"), 3.);
    assert_eq!(s.state(), State::Deciding);
    s.reply(2, Some("planning"), 4.);
    s.reply(2, Some("type:hello\ndelete"), 5.);
    assert_eq!(s.state(), State::Error);
    assert_eq!(s.desktop(), None);
}
fn planning() -> Session {
    let mut s = Session::default();
    s.start_ai(0.);
    s.bind_frame(9);
    s.reply(1, Some("planning"), 1.);
    s
}
#[test]
fn confirm_each_and_cancel_queue() {
    let mut s = planning();
    s.plan(
        1,
        Some(9),
        &[
            "send:sample".into(),
            "send:sample".into(),
            "open:notes".into(),
        ],
        2.,
    );
    assert_eq!(s.state(), State::Waiting);
    s.confirm(1, 1, 3.);
    s.tick(1, 5.);
    assert_eq!(s.state(), State::Waiting);
    assert_eq!(s.finished.len(), 1);
    s.confirm(1, 1, 5.1);
    assert_eq!(s.state(), State::Waiting);
    assert_eq!(s.engine.pending().unwrap().id, 2);
    s.escape(6.);
    s.escape(6.1);
    s.confirm(1, 1, 7.);
    s.tick(1, 10.);
    assert_eq!(s.state(), State::Stopped);
    assert_eq!(s.finished.len(), 1);
}
#[test]
fn reject_malformed_or_stale() {
    for (id, raw) in [(9, "invalid"), (8, "go:documents")] {
        let mut s = planning();
        s.plan(1, Some(id), &["open:notes".into(), raw.into()], 2.);
        assert_eq!(s.state(), State::Error);
        assert!(s.pending().is_none());
    }
    let mut s = planning();
    s.plan(
        1,
        Some(9),
        &["open:notes".into(), "go:documents".into()],
        2.,
    );
    s.invalidate_frame(Some(10), 3.);
    s.tick(1, 6.);
    assert!(s.desktop().is_none());
}
