//! Reference test for the `helix-undo-branch-test` task, adapted from the unit
//! test of Helix commit `199fb1bd` to use only the public API. The grader uses
//! it to check the pinned revision and the restored bug before any trial. The
//! agent never sees it, and it does not grade the agent's tests.

use helix_core::history::{History, State, UndoKind};
use helix_core::{Rope, Selection, Transaction};

fn append(history: &mut History, state: &mut State, text: &str) {
    let end = state.doc.len_chars();
    let txn = Transaction::change(&state.doc, [(end, end, Some(text.into()))].into_iter());
    history.commit_revision(&txn, state);
    txn.apply(&mut state.doc);
}

fn apply(state: &mut State, txn: Option<&Transaction>) {
    txn.unwrap().apply(&mut state.doc);
}

#[test]
fn redo_after_earlier_restores_the_undone_branch() {
    let mut history = History::default();
    let mut state = State {
        doc: Rope::from("a"),
        selection: Selection::point(0),
    };

    append(&mut history, &mut state, "b");
    append(&mut history, &mut state, "c");
    apply(&mut state, history.undo());
    append(&mut history, &mut state, "d");
    for txn in history.earlier(UndoKind::Steps(1)) {
        txn.apply(&mut state.doc);
    }
    assert_eq!(state.doc, "abc");

    apply(&mut state, history.undo());
    apply(&mut state, history.redo());
    assert_eq!(state.doc, "abc");
}
