use std::path::Path;

use interpreter::feedback::{FeedbackTurn, save_turn};

#[test]
fn saves_the_complete_correction_turn_as_json() {
    let temp = tempfile::tempdir().unwrap();
    let turn = FeedbackTurn::new(
        "list project files",
        "ls /not-a-real-directory",
        "find . -maxdepth 1 -type f",
    );

    let path = save_turn(temp.path(), &turn).unwrap();
    let saved: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();

    assert!(
        path.parent()
            .is_some_and(|parent| parent == Path::new(temp.path()))
    );
    assert_eq!(saved["input"], "list project files");
    assert_eq!(saved["failed_output"], "ls /not-a-real-directory");
    assert_eq!(saved["corrected_feedback"], "find . -maxdepth 1 -type f");
}

#[cfg(unix)]
#[test]
fn saves_feedback_with_owner_only_permissions() {
    use std::os::unix::fs::PermissionsExt;

    let temp = tempfile::tempdir().unwrap();
    let turn = FeedbackTurn::new("prompt", "bad-command", "correct-command");
    let path = save_turn(temp.path(), &turn).unwrap();

    assert_eq!(
        std::fs::metadata(path).unwrap().permissions().mode() & 0o777,
        0o600
    );
}

#[test]
fn rejects_blank_corrections() {
    let temp = tempfile::tempdir().unwrap();
    let turn = FeedbackTurn::new("prompt", "bad-command", "   \n\t");

    let error = save_turn(temp.path(), &turn).unwrap_err();

    assert!(error.to_string().contains("must not be blank"));
}
