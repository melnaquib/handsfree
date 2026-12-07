#![allow(clippy::unwrap_used, clippy::expect_used)]
use serde_json::json;

use super::*;

fn cel(body: &str) -> Expr {
    Expr {
        scheme: "cel".into(),
        kind: "bool".into(),
        body: body.into(),
    }
}

fn engine_with(results: Value) -> CelSeqEngine {
    let engine = CelSeqEngine::default();
    let Value::Object(map) = results else {
        panic!("not an object")
    };
    engine.set_vars(Arc::new(map));
    engine
}

#[test]
fn a_condition_reads_the_results_as_steps_by_id() {
    let e = engine_with(json!({"1": {"ok": true, "n": 3}, "2.1": "text", "3": [1, 2]}));
    assert_eq!(e.eval(&cel("steps['1'].ok")).unwrap(), json!(true));
    assert_eq!(e.eval(&cel("steps['1'].n > 2")).unwrap(), json!(true));
    assert_eq!(e.eval(&cel("steps['2.1'] == 'text'")).unwrap(), json!(true));
    assert_eq!(e.eval(&cel("size(steps['3']) == 2")).unwrap(), json!(true));
    assert_eq!(e.eval(&cel("steps['1'].n + 1")).unwrap(), json!(4));
    assert_eq!(e.eval(&cel("steps['2.1']")).unwrap(), json!("text"));
}

#[test]
fn json_integers_are_ints_so_they_add_and_compare_with_literals() {
    let e =
        engine_with(json!({"1": {"n": 3, "big": 18446744073709551615u64, "f": 1.5, "neg": -2}}));
    assert_eq!(e.eval(&cel("steps['1'].n + 1 == 4")).unwrap(), json!(true));
    assert_eq!(e.eval(&cel("steps['1'].neg * 2")).unwrap(), json!(-4));
    assert_eq!(e.eval(&cel("steps['1'].f + 1.0")).unwrap(), json!(2.5));
    assert_eq!(e.eval(&cel("steps['1'].big > 1u")).unwrap(), json!(true));
}

#[test]
fn a_step_that_is_not_done_is_an_evaluation_error() {
    let e = engine_with(json!({"1": 1}));
    assert!(matches!(
        e.eval(&cel("steps['2'] == 1")),
        Err(StepError::Failed(_))
    ));
    assert!(matches!(
        e.eval(&cel("steps['1'].x")),
        Err(StepError::Failed(_))
    ));
    // `has` and `in` can ask without an error.
    assert_eq!(e.eval(&cel("'2' in steps")).unwrap(), json!(false));
    assert_eq!(e.eval(&cel("'1' in steps")).unwrap(), json!(true));
}

#[test]
fn set_vars_replaces_what_the_next_evaluation_reads() {
    let e = engine_with(json!({}));
    assert!(e.eval(&cel("steps['1'] == 5")).is_err());
    let mut map = VarMap::new();
    map.insert("1".into(), json!(5));
    e.set_vars(Arc::new(map));
    assert_eq!(e.eval(&cel("steps['1'] == 5")).unwrap(), json!(true));
    assert_eq!(e.vars().len(), 1);
}

#[test]
fn bad_expressions_are_refused_with_a_message() {
    let e = engine_with(json!({}));
    let not_cel = Expr {
        scheme: "starlark".into(),
        ..cel("true")
    };
    assert!(matches!(e.eval(&not_cel), Err(StepError::BadArgs(m)) if m.contains("starlark")));
    assert!(matches!(e.eval(&cel("1 +")), Err(StepError::BadArgs(_))));
    let long = "1".repeat(MAX_EXPR_LEN + 1);
    assert!(matches!(e.eval(&cel(&long)), Err(StepError::BadArgs(m)) if m.contains("more than")));
}

#[test]
fn a_parsed_program_is_kept_by_its_text() {
    let e = engine_with(json!({"1": 1}));
    for _ in 0..3 {
        assert_eq!(e.eval(&cel("steps['1'] == 1")).unwrap(), json!(true));
    }
    assert_eq!(e.programs.lock().unwrap().len(), 1);
}

#[test]
fn evaluations_do_not_wait_for_each_other() {
    let e = Arc::new(engine_with(json!({"1": 1})));
    let threads: Vec<_> = (0..4)
        .map(|_| {
            let e = Arc::clone(&e);
            std::thread::spawn(move || e.eval(&cel("steps['1'] == 1")).unwrap())
        })
        .collect();
    for t in threads {
        assert_eq!(t.join().unwrap(), json!(true));
    }
}
