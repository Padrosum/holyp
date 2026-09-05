# bash completion for holyp
_holyp() {
    local cur prev
    COMPREPLY=()
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD-1]}"
    local opts="-h --help -V --version -e --eval -b --bytecode --ast -d --debug -i --repl test bench"
    case "$prev" in
        -e|--eval)
            return
            ;;
        test|--bytecode|--ast|--debug|-b|-d)
            COMPREPLY=( $(compgen -f -- "$cur") )
            return
            ;;
    esac
    if [[ "$cur" == -* ]]; then
        COMPREPLY=( $(compgen -W "$opts" -- "$cur") )
    else
        COMPREPLY=( $(compgen -W "$opts" -f -- "$cur") )
    fi
}
complete -F _holyp holyp
