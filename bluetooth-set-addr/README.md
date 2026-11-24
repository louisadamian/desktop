# bluetooth-set-addr

Set the bluetooth mac address for your wireless card each boot.

when dual booting it is convenient to have different MAC addresses for different OSs so they can be paired to separately.

usage: `install.sh XX:XX:XX:XX:XX:XX` where `XX:XX:XX:XX:XX:XX` is your new MAC address. It is best leave the vendor prefix the same as your existing address and only edit the last character. you can your current MAC address by running `bluetoothctl list`

after installing to change the address without rebooting run
```bash
systemctl daemon reload
systemctl restart bluetooth
```
