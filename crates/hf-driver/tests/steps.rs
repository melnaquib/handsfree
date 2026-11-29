//! Steps that take only the parameters they need, through `step_read` and `step_act`.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use hf_driver::{
    op_act, op_read, step_act, step_read, BuildError, DriverRunContext, OpError, OpResult, OpSet,
};
use serde_json::json;

type Ctx = DriverRunContext<()>;

#[step_read]
/// No parameters at all.
fn ping() -> OpResult {
    Ok(json!("pong"))
}

#[step_read]
fn id_of(#[target] id: u32) -> OpResult {
    Ok(json!(id))
}

#[step_act(safety(destructive = false))]
fn greet(#[ctx] _ctx: &Ctx, name: String, times: Option<u32>) -> OpResult {
    Ok(json!(format!("{name}x{}", times.unwrap_or(1))))
}

#[step_act]
fn maybe(#[target] id: Option<u32>) -> OpResult {
    Ok(json!(id))
}

fn call(set: &OpSet<()>, name: &str, target: Option<&str>, args: serde_json::Value) -> OpResult {
    let ctx = DriverRunContext::empty();
    let (_, op) = set.find(name).unwrap();
    op(target, args, Some(&ctx))
}

fn build() -> Result<OpSet<()>, BuildError> {
    let mut set = OpSet::new("test");
    op_read!(set, ping, id_of);
    op_act!(set, greet, maybe => "perhaps");
    Ok(set)
}

fn set() -> OpSet<()> {
    build().unwrap()
}

#[test]
fn a_step_without_parameters_ignores_target_and_arguments() {
    let s = set();
    assert_eq!(
        call(&s, "ping", Some("x"), json!({"a": 1})).unwrap(),
        json!("pong")
    );
}

#[test]
fn the_target_is_parsed_and_required() {
    let s = set();
    assert_eq!(call(&s, "id_of", Some("7"), json!(null)).unwrap(), json!(7));
    assert!(matches!(
        call(&s, "id_of", None, json!(null)),
        Err(OpError::MissingTarget)
    ));
    assert!(matches!(
        call(&s, "id_of", Some("x"), json!(null)),
        Err(OpError::BadTarget(_))
    ));
}

#[test]
fn an_option_target_may_be_missing() {
    let s = set();
    assert_eq!(call(&s, "perhaps", None, json!(null)).unwrap(), json!(null));
    assert_eq!(
        call(&s, "perhaps", Some("3"), json!(null)).unwrap(),
        json!(3)
    );
    assert!(matches!(
        call(&s, "perhaps", Some("x"), json!(null)),
        Err(OpError::BadTarget(_))
    ));
}

#[test]
fn arguments_are_read_by_name_and_option_ones_may_be_missing() {
    let s = set();
    assert_eq!(
        call(&s, "greet", None, json!({"name": "a"})).unwrap(),
        json!("ax1")
    );
    assert_eq!(
        call(&s, "greet", None, json!({"name": "a", "times": 3})).unwrap(),
        json!("ax3")
    );
    assert!(matches!(
        call(&s, "greet", None, json!({})),
        Err(OpError::BadArgs(_))
    ));
    assert!(matches!(
        call(&s, "greet", None, json!({"name": 5})),
        Err(OpError::BadArgs(_))
    ));
}

#[test]
fn a_step_that_takes_the_context_fails_without_one() {
    let s = set();
    let (_, op) = s.find("greet").unwrap();
    assert!(matches!(
        op(None, json!({"name": "a"}), None),
        Err(OpError::NoContext)
    ));
}

#[test]
fn a_step_can_be_called_directly_with_its_own_parameters() {
    assert_eq!(id_of(9).unwrap(), json!(9));
    assert_eq!(maybe(None).unwrap(), json!(null));
}

#[test]
fn names_default_to_the_function_name_and_can_be_renamed() {
    let caps = set().caps();
    assert_eq!(caps.read_ops, ["id_of", "ping"]);
    assert_eq!(caps.act_ops, ["greet", "perhaps"]);
}

#[test]
fn the_macro_fails_on_a_duplicate_name() {
    fn twice() -> Result<OpSet<()>, BuildError> {
        let mut set = OpSet::new("d");
        op_read!(set, ping);
        op_act!(set, maybe => "ping");
        Ok(set)
    }
    assert_eq!(twice().err(), Some(BuildError::DuplicateOp("ping")));
}
