#!/usr/bin/env bash
set -eu

ADDR=${1:?usage: install.sh XX:XX:XX:XX:XX:XX}
[[ $ADDR =~ ^([0-9A-Fa-f]{2}:){5}[0-9A-Fa-f]{2}$ ]] || {
    echo "'$ADDR' is not a Bluetooth address" >&2
    exit 1
}
cd "$(dirname "$0")"
install -m 755 bt-set-addr /usr/local/sbin

DIR=$(dirname "$(systemctl show -p FragmentPath --value bluetooth.service)")
install -m 644 bt-set-addr.service $DIR

FILE="$DIR/bt-set-addr.service"
sed -i "s|^\(ExecStart=/usr/local/sbin/bt-set-addr\).*|\1 $ADDR|" "$FILE"
systemctl daemon-reload
systemctl enable bt-set-addr.service
