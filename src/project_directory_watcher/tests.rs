//! PP-DIR-005: deterministic watcher notification shutdown regression tests.
//! The callback is the same notification path invoked by the OS watcher.

use super::WatcherNotificationGate;
use crate::project_panel_api::ProjectPanelRefreshHandle;
use std::{sync::mpsc, thread};

/// PP-DIR-005-STOP-01: a retained callback cannot publish after owner drop.
#[test]
fn pp_dir_005_stop_01_callback_lifetime() {
    let refresh = ProjectPanelRefreshHandle::default();
    let gate = WatcherNotificationGate::new(refresh.clone());
    let notify = gate.callback();

    assert!(!refresh.take_pending());
    notify();
    assert!(refresh.take_pending());
    assert!(!refresh.take_pending());

    drop(gate);
    notify();
    assert!(!refresh.take_pending());
}

/// PP-DIR-005-STOP-02: control both notification/stop orders without sleeps
/// or dependence on OS event delivery.
#[test]
fn pp_dir_005_stop_02_notification_and_stop_order() {
    for stop_first in [true, false] {
        let refresh = ProjectPanelRefreshHandle::default();
        let mut gate = Some(WatcherNotificationGate::new(refresh.clone()));
        let notify = gate.as_ref().unwrap().callback();
        let (ready_tx, ready_rx) = mpsc::channel();
        let (proceed_tx, proceed_rx) = mpsc::channel();

        let worker = thread::spawn(move || {
            // The callback exists on another thread before shutdown begins.
            ready_tx.send(()).unwrap();
            proceed_rx.recv().unwrap();
            notify();
        });
        ready_rx.recv().unwrap();

        if stop_first {
            drop(gate.take());
        }
        proceed_tx.send(()).unwrap();
        worker.join().unwrap();
        drop(gate);

        // A completed notification stays pending; a late one is rejected.
        assert_eq!(refresh.take_pending(), !stop_first);
        assert!(!refresh.take_pending());
    }
}

/// PP-DIR-005-STOP-03: retiring one watcher must not clear or disable
/// requests from a different watcher sharing the same refresh handle.
#[test]
fn pp_dir_005_stop_03_independent_watchers() {
    let refresh = ProjectPanelRefreshHandle::default();
    let old = WatcherNotificationGate::new(refresh.clone());
    let new = WatcherNotificationGate::new(refresh.clone());
    let old_notify = old.callback();
    let new_notify = new.callback();

    new_notify();
    drop(old);
    assert!(refresh.take_pending());
    assert!(!refresh.take_pending());

    old_notify();
    assert!(!refresh.take_pending());
    new_notify();
    assert!(refresh.take_pending());
    assert!(!refresh.take_pending());

    drop(new);
    new_notify();
    assert!(!refresh.take_pending());
}
