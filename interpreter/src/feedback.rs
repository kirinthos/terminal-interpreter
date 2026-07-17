//! Interactive correction capture and durable feedback storage.
//!
//! A shell integration remembers the prompt and command produced by the most
//! recent interpreter invocation. Its correction binding opens [`run`], which
//! shows both values and saves the user's replacement command as JSON.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow};
use cursive::Cursive;
use cursive::traits::*;
use cursive::views::{Dialog, LinearLayout, TextArea, TextView};
use serde::{Deserialize, Serialize};

const CORRECTION_NAME: &str = "feedback_correction";
const CORRECTED_COMMANDS_FILE: &str = "corrected_commands.json";

/// A complete correction turn captured from the shell widget.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedbackTurn {
    pub input: String,
    pub failed_output: String,
    pub corrected_feedback: String,
}

impl FeedbackTurn {
    pub fn new(
        input: impl Into<String>,
        failed_output: impl Into<String>,
        corrected_feedback: impl Into<String>,
    ) -> Self {
        Self {
            input: input.into(),
            failed_output: failed_output.into(),
            corrected_feedback: corrected_feedback.into(),
        }
    }
}

/// The platform's user-data feedback directory.
///
/// On Linux this is `~/.local/share/interpreter/feedback`, unless XDG data
/// directories have been customized.
pub fn default_feedback_directory() -> Result<PathBuf> {
    let dirs = directories::ProjectDirs::from("", "", "interpreter")
        .ok_or_else(|| anyhow!("could not determine the interpreter data directory"))?;
    Ok(dirs.data_local_dir().join("feedback"))
}

/// Append a correction to `corrected_commands.json`. Empty corrections are
/// rejected so accidental Ctrl-R invocations do not create unusable examples.
pub fn save_turn(directory: &Path, turn: &FeedbackTurn) -> Result<PathBuf> {
    if turn.corrected_feedback.trim().is_empty() {
        return Err(anyhow!("corrected feedback must not be blank"));
    }

    std::fs::create_dir_all(directory)
        .with_context(|| format!("creating feedback directory {}", directory.display()))?;

    let path = directory.join(CORRECTED_COMMANDS_FILE);
    let mut turns: Vec<FeedbackTurn> = match std::fs::read_to_string(&path) {
        Ok(json) => serde_json::from_str(&json)
            .with_context(|| format!("parsing feedback file {}", path.display()))?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(error) => {
            return Err(error).with_context(|| format!("reading feedback file {}", path.display()));
        }
    };
    turns.push(turn.clone());
    let json = serde_json::to_string_pretty(&turns).context("serializing feedback turns")?;
    std::fs::write(&path, json)
        .with_context(|| format!("writing feedback file {}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))
            .with_context(|| format!("securing feedback file {}", path.display()))?;
    }
    Ok(path)
}

/// Open the correction TUI for a generated command.
///
/// The source prompt and failed command remain read-only. The text area accepts
/// the command that should have been produced; selecting **Save correction**
/// persists the three values in the feedback directory.
pub fn run(input: String, failed_output: String) -> Result<()> {
    let directory = default_feedback_directory()?;
    let mut siv = cursive::default();

    let details = LinearLayout::vertical()
        .child(TextView::new("Input").style(cursive::theme::Effect::Bold))
        .child(TextView::new(input.clone()).scrollable().fixed_height(3))
        .child(TextView::new("Generated command (to correct)").style(cursive::theme::Effect::Bold))
        .child(
            TextView::new(failed_output.clone())
                .scrollable()
                .fixed_height(3),
        )
        .child(TextView::new("Corrected command").style(cursive::theme::Effect::Bold))
        .child(TextArea::new().with_name(CORRECTION_NAME).fixed_height(5));

    siv.add_layer(
        Dialog::around(details)
            .title("Correct interpreter command")
            .button("Save correction", move |s| {
                let corrected = s
                    .call_on_name(CORRECTION_NAME, |view: &mut TextArea| {
                        view.get_content().to_string()
                    })
                    .unwrap_or_default();
                let turn = FeedbackTurn::new(input.clone(), failed_output.clone(), corrected);
                match save_turn(&directory, &turn) {
                    Ok(path) => {
                        s.pop_layer();
                        s.add_layer(
                            Dialog::text(format!("Saved correction to {}", path.display()))
                                .title("Correction saved")
                                .button("Done", Cursive::quit),
                        );
                    }
                    Err(error) => s.add_layer(Dialog::info(error.to_string())),
                }
            })
            .button("Cancel", Cursive::quit),
    );
    siv.run();
    Ok(())
}
