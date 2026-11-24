#!/usr/bin/env bash

install -m 755 bt-set-addr /usr/local/sbin
LINE="ExecStartPre=/usr/local/sbin/bt-set-addr $1"
FILE=$(
    systemctl show -p FragmentPath --value bluetooth.service
)
grep -qxF "$LINE" "$FILE" || sed -i "/^\[Service\]/a $LINE" "$FILE"
