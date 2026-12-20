#!/bin/sh
set -eu
export PATH=/opt/homebrew/opt/postgresql@17/bin:$PATH
export RELAY_TEST_SOCKET=$(mktemp -d /private/tmp/relay-pg.XXXXXX)
cleanup_cluster() {
    if [ -f "$RELAY_TEST_SOCKET/db/postmaster.pid" ]; then
        pg_ctl -D "$RELAY_TEST_SOCKET/db" stop || return
    fi
    case "$RELAY_TEST_SOCKET" in
        /private/tmp/relay-pg.??????) rm -rf -- "$RELAY_TEST_SOCKET" ;;
    esac
}
trap cleanup_cluster EXIT
initdb --no-locale -E UTF8 -D "$RELAY_TEST_SOCKET/db" -A trust > "$RELAY_TEST_SOCKET/init.log"
pg_ctl -D "$RELAY_TEST_SOCKET/db" -o "-h '' -k $RELAY_TEST_SOCKET" -l "$RELAY_TEST_SOCKET/log" start
cargo test --locked postgres_live -- --ignored
