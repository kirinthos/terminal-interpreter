# terminal-interpreter / interpreter — zsh integration
#
# Source this file from ~/.zshrc:
#
#     source /path/to/terminal-interpreter/shell/interpreter.zsh
#
# Press Ctrl-G on the command line to send the current buffer to
# `interpreter` and replace it in-place with the generated command. Ctrl-R
# opens a correction TUI for the most recent generated command. Rebind with
# INTERPRETER_KEY or INTERPRETER_FEEDBACK_KEY (zsh escape syntax, e.g. '^G').

: ${INTERPRETER_BIN:=interpreter}
: ${INTERPRETER_KEY:=^G}
: ${INTERPRETER_FEEDBACK_KEY:=^R}
if [[ -z ${INTERPRETER_CONFIG+x} ]]; then
  case "$(uname -s)" in
    Darwin) INTERPRETER_CONFIG="$HOME/Library/Application Support/interpreter/config.json" ;;
    *)      INTERPRETER_CONFIG="${XDG_CONFIG_HOME:-$HOME/.config}/interpreter/config.json" ;;
  esac
fi

_interpreter_widget() {
  emulate -L zsh
  local input=$BUFFER

  # `zle -R msg` shows a transient status below the prompt.
  zle -R "interpreter: thinking…"

  local output rc
  output=$("$INTERPRETER_BIN" --config "$INTERPRETER_CONFIG" -- "$input" 2>/dev/null)
  rc=$?

  # Always force a full redraw before mutating BUFFER or printing messages,
  # otherwise the "thinking…" status line bleeds into the new prompt.
  if (( rc != 0 )); then
    zle reset-prompt
    zle -M "interpreter: failed (exit $rc)"
    return 1
  fi

  # Trim trailing newline; the binary prints exactly one line.
  output=${output%$'\n'}
  if [[ -z $output ]]; then
    zle reset-prompt
    zle -M "interpreter: empty response"
    return 1
  fi

  BUFFER=$output
  CURSOR=${#BUFFER}
  typeset -g _INTERPRETER_LAST_INPUT=$input
  typeset -g _INTERPRETER_LAST_OUTPUT=$output
  zle reset-prompt
}

_interpreter_feedback_widget() {
  emulate -L zsh
  if [[ -z ${_INTERPRETER_LAST_INPUT+x} || -z ${_INTERPRETER_LAST_OUTPUT+x} ]]; then
    zle -M "interpreter: no generated command is available to correct"
    return 1
  fi
  "$INTERPRETER_BIN" --feedback \
    --feedback-input "$_INTERPRETER_LAST_INPUT" \
    --failed-output "$_INTERPRETER_LAST_OUTPUT"
  zle reset-prompt
}

zle -N _interpreter_widget
zle -N _interpreter_feedback_widget
bindkey "$INTERPRETER_KEY" _interpreter_widget
bindkey "$INTERPRETER_FEEDBACK_KEY" _interpreter_feedback_widget
