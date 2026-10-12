Require bash
Require fzf
Require git
Require jq
Require zk

Set Shell "bash"
Set FontFamily "UDEV Gothic NF"
Set FontSize 22
Set Width 1440
Set Height 900
Set Theme "Catppuccin Mocha"
Set Padding 28
Set WindowBar "ColorfulRight"
Set WindowBarSize 38
Set TypingSpeed 45ms
Set CursorBlink false

Hide
Type "cd ../.." Enter
Type "bash docs/media/source/setup-showcase-fixture.sh /private/tmp/tador-showcase-browse . && echo READY" Enter
Wait+Screen /READY/
Type "cd /private/tmp/tador-showcase-browse/worktree/tador-demo" Enter
Type "export XDG_DATA_HOME=/private/tmp/tador-showcase-browse/data XDG_CONFIG_HOME=/private/tmp/tador-showcase-browse/config" Enter
Type "export PS1=$(tput setaf 6)'❯ '$(tput sgr0)" Enter
Type "export FZF_DEFAULT_OPTS='--layout=reverse --color=bg+:#313244,bg:#1e1e2e,fg:#cdd6f4,fg+:#cdd6f4,hl:#f38ba8,hl+:#f38ba8,prompt:#cba6f7,pointer:#f5e0dc,header:#89b4fa,info:#a6e3a1,border:#6c7086'" Enter
Type "clear" Enter
Show

Type "zk browse" Sleep 500ms Enter
Wait+Screen /browse>/
Type "reliability" Sleep 2s
Screenshot "zk-browse.png"
Escape
