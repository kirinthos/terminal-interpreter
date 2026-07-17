use clap::Parser;
use interpreter::cli::Cli;

#[test]
fn parses_feedback_mode_with_the_original_input_and_failed_command() {
    let cli = Cli::try_parse_from([
        "interpreter",
        "--feedback",
        "--feedback-input",
        "show the current directory",
        "--failed-output",
        "pwd --not-a-real-option",
    ])
    .unwrap();

    assert!(cli.feedback);
    assert_eq!(
        cli.feedback_input.as_deref(),
        Some("show the current directory")
    );
    assert_eq!(
        cli.failed_output.as_deref(),
        Some("pwd --not-a-real-option")
    );
}
