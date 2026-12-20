# Shell do rice (bash): prompt Starship, fastfetch, aliases e ferramentas modernas.
# Carregado pelo ~/.bashrc (bloco "rice: shell") — edite à vontade.
# Desligar o fastfetch automático: export RICE_NO_FASTFETCH=1

case $- in
    *i*) ;;
    *) return 0 ;;
esac

# ----- Histórico -----
HISTSIZE=10000
HISTFILESIZE=20000
HISTIGNORE='&:ls:ll:la:cd:clear:exit'
shopt -s histappend checkwinsize

# ----- Cores em apps de terminal -----
export COLORTERM="${COLORTERM:-truecolor}"
export CLICOLOR=1
export BAT_THEME="${BAT_THEME:-ansi}"

# ----- Aliases -----
alias grep='grep --color=auto'
alias df='df -h'
alias free='free -h'
alias ..='cd ..'
alias ...='cd ../..'
alias rice-theme="$HOME/.local/bin/rice/theme"
alias rice-settings="$HOME/.local/bin/rice-settings"
alias rice-wallpaper="$HOME/.local/bin/rice-wallpaper"

if command -v eza >/dev/null 2>&1; then
    alias ls='eza --icons --group-directories-first'
    alias ll='eza -lh --icons --group-directories-first'
    alias la='eza -lah --icons --group-directories-first'
    alias lt='eza --tree --level=2 --icons --group-directories-first'
fi

if command -v bat >/dev/null 2>&1; then
    alias cat='bat --style=plain --paging=never'
    alias bathelp='bat --plain --language=help'
fi

# ----- zoxide (cd inteligente com memória de diretórios) -----
if command -v zoxide >/dev/null 2>&1; then
    eval "$(zoxide init bash)"
fi

# ----- fzf (cores do matugen + fd) -----
if [ -f "$HOME/.config/rice/fzf.sh" ]; then
    # shellcheck disable=SC1091
    . "$HOME/.config/rice/fzf.sh"
fi
if command -v fzf >/dev/null 2>&1; then
    if [ -z "${FZF_DEFAULT_COMMAND:-}" ] && command -v fd >/dev/null 2>&1; then
        export FZF_DEFAULT_COMMAND='fd --type f --hidden --follow --exclude .git'
    fi
    eval "$(fzf --bash)"
fi

# ----- Prompt: Starship (tema em ~/.config/starship.toml, gerado pelo matugen) -----
if command -v starship >/dev/null 2>&1; then
    eval "$(starship init bash)"
else
    PS1='\[\e[1;35m\]\u@\h\[\e[0m\] \[\e[1;36m\]\w\[\e[0m\] \$ '
fi

# ----- Fastfetch ao abrir um terminal novo (uma vez por sessão) -----
if [ -z "${RICE_FASTFETCH_SHOWN:-}" ] && [ -z "${RICE_NO_FASTFETCH:-}" ] && [ -t 1 ] && command -v fastfetch >/dev/null 2>&1; then
    export RICE_FASTFETCH_SHOWN=1
    fastfetch
fi
