if ! command -v nvm >/dev/null 2>&1; then
    if [ -z "${NVM_DIR:-}" ]; then
        if [ -n "${XDG_CONFIG_HOME:-}" ] && [ -s "$XDG_CONFIG_HOME/nvm/nvm.sh" ]; then
            NVM_DIR="$XDG_CONFIG_HOME/nvm"
        else
            NVM_DIR="$HOME/.nvm"
        fi
    fi
    for relay_nvm in "$NVM_DIR/nvm.sh" /opt/homebrew/opt/nvm/nvm.sh /usr/local/opt/nvm/nvm.sh; do
        if [ -s "$relay_nvm" ]; then
            export NVM_DIR
            . "$relay_nvm" --no-use || exit $?
            break
        fi
    done
    unset relay_nvm
fi
if command -v nvm >/dev/null 2>&1; then
    nvm use || exit $?
fi
