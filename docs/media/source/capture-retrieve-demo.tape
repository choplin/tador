Output "capture-retrieve-demo.gif"

Require bash
Require git
Require jq
Require zk

Set Shell "bash"
Set FontFamily "UDEV Gothic NF"
Set FontSize 20
Set Width 1200
Set Height 675
Set Theme "Catppuccin Mocha"
Set Padding 28
Set WindowBar "ColorfulRight"
Set WindowBarSize 38
Set Framerate 30
Set TypingSpeed 45ms
Set CursorBlink false

Hide
Type "cd ../.." Enter
Type "bash docs/media/source/setup-showcase-fixture.sh /private/tmp/tador-showcase-capture . && echo READY" Enter
Wait+Screen /READY/
Type "cd /private/tmp/tador-showcase-capture/worktree/tador-demo" Enter
Type "export XDG_DATA_HOME=/private/tmp/tador-showcase-capture/data XDG_CONFIG_HOME=/private/tmp/tador-showcase-capture/config" Enter
Type "export PAGER=cat" Enter
Type "export PS1=$(tput setaf 6)'❯ '$(tput sgr0)" Enter
Type "export PROMPT_COMMAND=echo" Enter
Type "clear" Enter
Show

Type "zk find 'bounded'" Sleep 500ms Enter
Wait+Screen /Timeout budget/
Sleep 3s

Type "zk show 'retry policy'" Sleep 500ms Enter
Wait+Screen /Modified:/
Sleep 4s
