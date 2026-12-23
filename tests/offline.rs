use freefall_demo::{Preview::*, Session, State::*};
#[test]
fn scenarios() {
    for (i, expected) in [
        Some(Notes),
        Some(Greeting),
        Some(Documents),
        Some(Draft),
        None,
        None,
    ]
    .into_iter()
    .enumerate()
    {
        let mut s = Session::default();
        s.start(i, 0.);
        for n in 1..10 {
            s.tick(1, 2. * n as f64)
        }
        if i == 3 {
            assert_eq!(s.state(), Waiting);
            assert_eq!(s.desktop(), None);
            s.confirm(1, 1, 20.);
            s.tick(1, 22.)
        }
        assert_eq!(
            s.state(),
            match i {
                4 => Error,
                5 => Stopped,
                _ => Completed,
            }
        );
        assert_eq!(s.desktop(), expected);
        assert_eq!(s.pending(), None);
    }
}
#[test]
fn cancel_and_replay() {
    for step in 0..=5 {
        let mut s = Session::default();
        s.start(3, 0.);
        for n in 1..=step {
            s.tick(1, 2. * n as f64)
        }
        if step == 5 {
            s.confirm(1, 1, 11.)
        }
        s.stop(12.);
        assert_eq!(s.pending(), None);
        s.tick(1, 14.);
        assert_eq!(s.desktop(), None);
        s.start(3, 15.);
        for n in 1..=4 {
            s.tick(2, 15. + 2. * n as f64)
        }
        s.confirm(1, 1, 24.);
        s.tick(1, 26.);
        assert_eq!(s.state(), Waiting);
        s.escape(27.);
        s.escape(27.1);
        assert_eq!(s.state(), Stopped);
        assert_eq!(s.pending(), None);
    }
}
#[test]
fn pause_and_deny() {
    let mut s = Session::default();
    s.ask_all = true;
    s.start(0, 0.);
    s.pause(1.);
    s.tick(1, 5.);
    assert_eq!(s.state(), Paused);
    s.pause(6.);
    for n in 1..=4 {
        s.tick(1, 6. + 2. * n as f64)
    }
    assert_eq!(s.state(), Waiting);
    s.stop(16.);
    s.confirm(1, 1, 17.);
    s.tick(1, 19.);
    assert_eq!(s.desktop(), None)
}

#[test]
fn invalid_scenario_fails_closed() {
    let mut s = Session::default();
    s.start(usize::MAX, 0.);
    s.tick(s.id(), 2.);
    assert_eq!(s.state(), Error);
    assert_eq!(s.pending(), None);
    assert_eq!(s.desktop(), None);
}

#[test]
fn paused_confirmation_cannot_be_accepted() {
    let mut s = Session::default();
    s.start(3, 0.);
    for n in 1..=4 {
        s.tick(1, 2. * n as f64);
    }
    s.pause(9.);
    s.confirm(1, 1, 10.);
    s.pause(11.);
    assert_eq!(s.state(), Waiting);
    s.confirm(1, 1, 12.);
    s.escape(12.1);
    s.tick(1, 14.);
    assert_eq!(s.state(), Stopped);
    assert_eq!(s.pending(), None);
    assert_eq!(s.desktop(), None);
}
