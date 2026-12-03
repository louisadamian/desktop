#!/usr/bin/env bash
set -eu

ADDR=${1:?usage: install.sh XX:XX:XX:XX:XX:XX}
[[ $ADDR =~ ^([0-9A-Fa-f]{2}:){5}[0-9A-Fa-f]{2}$ ]] || {
  echo "'$ADDR' is not a Bluetooth address" >&2
  exit 1
}

cd "$(dirname "$0")"
WAIT_HCI_F="$PWD/bt-wait-hci/target/release/bt-wait-hci"
if [[ ! -f "$WAIT_HCI_F" ]]; then
  cd bt-wait-hci && cargo build --release && cd ../
fi
install -m 755 "$WAIT_HCI_F" /usr/local/sbin/bt-wait-hci
install -m 755 bt-set-addr /usr/local/sbin/bt-set-addr

DIR=$(dirname "$(systemctl show -p FragmentPath --value bluetooth.service)")
install -m 644 bt-set-addr.service "$DIR"

FILE="$DIR/bt-set-addr.service"
sed -i "s|^\(ExecStart=/usr/local/sbin/bt-set-addr\).*|\1 $ADDR|" "$FILE"
systemctl daemon-reload
systemctl enable bt-set-addr.service
