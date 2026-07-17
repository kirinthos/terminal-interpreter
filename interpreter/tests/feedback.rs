use interpreter::feedback::{FeedbackTurn, save_turn};

#[test]
fn appends_complete_correction_turns_to_one_json_list() {
    let temp = tempfile::tempdir().unwrap();
    let first = FeedbackTurn::new(
        "list project files",
        "ls /not-a-real-directory",
        "find . -maxdepth 1 -type f",
    );
    let second = FeedbackTurn::new("show current directory", "pwd --bad", "pwd");

    let path = save_turn(temp.path(), &first).unwrap();
    let second_path = save_turn(temp.path(), &second).unwrap();
    let saved: Vec<serde_json::Value> =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();

    assert_eq!(path, temp.path().join("corrected_commands.json"));
    assert_eq!(second_path, path);
    assert_eq!(saved.len(), 2);
    assert_eq!(saved[0]["input"], "list project files");
    assert_eq!(saved[0]["failed_output"], "ls /not-a-real-directory");
    assert_eq!(saved[0]["corrected_feedback"], "find . -maxdepth 1 -type f");
    assert_eq!(saved[1]["corrected_feedback"], "pwd");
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
