# terminal-interpreter / interpreter — fish integration
#
# Source this file from ~/.config/fish/config.fish (or drop it in
# ~/.config/fish/conf.d/ to autoload):
#
#     source /path/to/terminal-interpreter/shell/interpreter.fish
#
# Press Ctrl-G on the command line to send the current buffer to
# `interpreter` and replace it in-place. Ctrl-R opens a correction TUI for the
# most recent generated command. Rebind with INTERPRETER_KEY or
# INTERPRETER_FEEDBACK_KEY (fish bind syntax, e.g. \cg, \ei).

set -q INTERPRETER_BIN; or set -g INTERPRETER_BIN interpreter
set -q INTERPRETER_KEY; or set -g INTERPRETER_KEY \cg
set -q INTERPRETER_FEEDBACK_KEY; or set -g INTERPRETER_FEEDBACK_KEY \cr
if not set -q INTERPRETER_CONFIG
  if test (uname -s) = Darwin
    set -g INTERPRETER_CONFIG "$HOME/Library/Application Support/interpreter/config.json"
  else
    set -g INTERPRETER_CONFIG "${XDG_CONFIG_HOME:-$HOME/.config}/interpreter/config.json"
  end
end

function _interpreter_widget
    set -l input (commandline)
    set -l output ($INTERPRETER_BIN --config "$INTERPRETER_CONFIG" -- "$input" 2>/dev/null)
    or return 1
    test -z "$output"; and return 1

    commandline -r -- "$output"
    commandline -f end-of-line
    set -g _INTERPRETER_LAST_INPUT "$input"
    set -g _INTERPRETER_LAST_OUTPUT "$output"
end

function _interpreter_feedback_widget
    if not set -q _INTERPRETER_LAST_INPUT; or not set -q _INTERPRETER_LAST_OUTPUT
        echo "interpreter: no generated command is available to correct" >&2
        return 1
    end
    $INTERPRETER_BIN --feedback \
        --feedback-input "$_INTERPRETER_LAST_INPUT" \
        --failed-output "$_INTERPRETER_LAST_OUTPUT"
    commandline -f repaint
end

bind $INTERPRETER_KEY _interpreter_widget
bind $INTERPRETER_FEEDBACK_KEY _interpreter_feedback_widget
