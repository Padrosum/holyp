#compdef holyp
_arguments -s \
  '(-h --help)'{-h,--help}'[show help]' \
  '(-V --version)'{-V,--version}'[show version]' \
  '(-e --eval)'{-e,--eval}'[eval snippet]:code:' \
  '(-b --bytecode)'{-b,--bytecode}'[dump bytecode]:file:_files -g "*.HC"' \
  '--ast[dump AST]:file:_files -g "*.HC"' \
  '(-d --debug)'{-d,--debug}'[step debugger]:file:_files -g "*.HC"' \
  '(-i --repl)'{-i,--repl}'[start REPL]' \
  '1: :->cmd' \
  '2:file:_files'
case $state in
  cmd)
    _alternative \
      'commands:command:(test bench)' \
      'files:file:_files -g "*.HC"'
    ;;
esac
