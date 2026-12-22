# shellcheck shell=sh disable=SC2154
# Talking to the person: language, questions with a default answer, headings.
# The flags and shared variables come from panel.sh.

# Prints the English or the Russian text. Extra arguments fill %s in both.
tr_() {
    text=$1
    [ "$lang" = ru ] && text=$2
    shift 2
    # shellcheck disable=SC2059 # The texts are ours.
    printf "$text" "$@"
}
tell() { printf '  %s\n' "$(tr_ "$@")"; }
good() { printf '  %s✓%s %s\n' "$green" "$plain" "$(tr_ "$@")"; }
warn() { printf '  %s!%s %s\n' "$yellow" "$plain" "$(tr_ "$@")" >&2; }
fail() {
    printf '\n  %s✗%s %s\n\n' "$red" "$plain" "$(tr_ "$@")" >&2
    exit 1
}
heading() { printf '\n%s%s%s\n' "$bold" "$(tr_ "$@")" "$plain"; }

# Asks on the terminal even when the script itself comes through a pipe. The answer goes to $answer.
question() {
    printf '%s ' "$1" >/dev/tty
    IFS= read -r answer </dev/tty || answer=
    [ -n "$answer" ] || answer=$2
}

# yes_no DEFAULT ENGLISH RUSSIAN
yes_no() {
    default=$1
    shift
    if [ "$default" = y ]; then hint=$(tr_ '[Y/n]' '[Д/н]'); else hint=$(tr_ '[y/N]' '[д/Н]'); fi
    while :; do
        question "  $(tr_ "$@") $hint" "$default"
        # Several patterns: a shell without UTF-8 compares the bytes of Д and д.
        case "$answer" in
            y | Y | yes | Yes | YES | д | Д | да | Да | ДА) return 0 ;;
            n | N | no | No | NO | н | Н | нет | Нет | НЕТ) return 1 ;;
        esac
    done
}

start_asking() {
    bold='' green='' yellow='' red='' plain=''
    if [ -t 1 ]; then
        bold=$(printf '\033[1m') green=$(printf '\033[32m') yellow=$(printf '\033[33m')
        red=$(printf '\033[31m') plain=$(printf '\033[0m')
    fi
    interactive=0
    if [ "$unattended" = 0 ] && [ -t 1 ] && (: </dev/tty) 2>/dev/null; then
        interactive=1
    fi
    if [ -z "$lang" ]; then
        lang=en
        if [ "$interactive" = 1 ]; then
            number=1
            case "${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}" in ru*) number=2 ;; esac
            printf '\n  1) English\n  2) Русский\n'
            question "  Language / Язык [$number]" "$number"
            case "$answer" in 2 | ru* | Ru* | р* | Р*) lang=ru ;; esac
        fi
    fi
    printf '\n%s  D E M A N D%s\n' "$bold" "$plain"
    tell 'Game servers that start when a friend joins and sleep when everybody leaves.' \
        'Игровые серверы, которые запускаются, когда заходит друг, и засыпают, когда все ушли.'
}
