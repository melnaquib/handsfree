use super::*;

#[test]
fn an_answer_is_returned_with_or_without_a_timeout() {
    assert_eq!(wait(|| 7, None), Some(7));
    assert_eq!(wait(|| 7, Some(Duration::from_secs(5))), Some(7));
}

#[test]
fn nobody_answering_is_none_not_an_answer() {
    let slow = || {
        thread::sleep(Duration::from_millis(300));
        MessageDialogResult::Yes
    };
    assert_eq!(wait(slow, Some(Duration::from_millis(20))), None);
}
