# terminal-interpreter / interpreter — bash integration
#
# Source this file from ~/.bashrc:
#
#     source /path/to/terminal-interpreter/shell/interpreter.bash
#
# Press Ctrl-G on the command line to send the current readline buffer to
# `interpreter` and replace it in-place. Ctrl-R opens a correction TUI for the
# most recent generated command. Rebind with INTERPRETER_KEY or
# INTERPRETER_FEEDBACK_KEY in readline syntax (e.g. '"\C-g"', '"\e i"').

: "${INTERPRETER_BIN:=interpreter}"
: "${INTERPRETER_KEY:=\"\\C-g\"}"
: "${INTERPRETER_FEEDBACK_KEY:=\"\\C-r\"}"
if [[ -z ${INTERPRETER_CONFIG+x} ]]; then
  case "$(uname -s)" in
    Darwin) INTERPRETER_CONFIG="$HOME/Library/Application Support/interpreter/config.json" ;;
    *)      INTERPRETER_CONFIG="${XDG_CONFIG_HOME:-$HOME/.config}/interpreter/config.json" ;;
  esac
fi

_interpreter_widget() {
  local input=$READLINE_LINE
  local output
  if ! output=$("$INTERPRETER_BIN" --config "$INTERPRETER_CONFIG" -- "$input" 2>/dev/null); then
    return 1
  fi
  output=${output%$'\n'}
  [[ -z $output ]] && return 1

  READLINE_LINE=$output
  READLINE_POINT=${#READLINE_LINE}
  _INTERPRETER_LAST_INPUT=$input
  _INTERPRETER_LAST_OUTPUT=$output
}

_interpreter_feedback_widget() {
  if [[ -z ${_INTERPRETER_LAST_INPUT+x} || -z ${_INTERPRETER_LAST_OUTPUT+x} ]]; then
    printf 'interpreter: no generated command is available to correct\n' >&2
    return 1
  fi
  "$INTERPRETER_BIN" --feedback \
    --feedback-input "$_INTERPRETER_LAST_INPUT" \
    --failed-output "$_INTERPRETER_LAST_OUTPUT"
}

# `bind -x` runs the function with READLINE_{LINE,POINT} exposed and writes
# them back to the buffer on return.
eval "bind -x '${INTERPRETER_KEY}: _interpreter_widget'"
eval "bind -x '${INTERPRETER_FEEDBACK_KEY}: _interpreter_feedback_widget'"
