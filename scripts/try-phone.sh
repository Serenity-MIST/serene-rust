#!/usr/bin/env bash
# The app in an emulator against the real Serene Link (its build for tests): pairs them, copies files both ways, breaks the Wi-Fi in the
# middle, and takes pictures of the screens. On GitHub's Linux machine: try-phone.sh <apk> <serene-link> <folder for the pictures>
set -uo pipefail
apk=$(realpath "$1"); link=$(realpath "$2"); mkdir -p "$3"; shots=$(realpath "$3"); w=$(mktemp -d); bad=0
sdk=${ANDROID_HOME:-$ANDROID_SDK_ROOT}; export PATH="$sdk/platform-tools:$sdk/emulator:$sdk/cmdline-tools/latest/bin:$PATH"; pkg=dev.serene.phone
expect() { if [[ $2 == 0 ]]; then echo "ok    $1"; else echo "FAIL  $1"; bad=1; fi; }
shot() { adb exec-out screencap -p > "$shots/$1.png"; }
until_() { local n=$1; shift; for ((i = 0; i < n; i++)); do "$@" > /dev/null 2>&1 && return 0; sleep 1; done; return 1; }
# taps what shows this text; fails when nothing does
tap() {
    adb shell uiautomator dump /sdcard/ui.xml > /dev/null 2>&1; adb exec-out cat /sdcard/ui.xml > "$w/ui.xml"
    local p; p=$(python3 -I - "$w/ui.xml" "$1" << 'PY'
import re, sys, xml.etree.ElementTree as t
for n in t.parse(sys.argv[1]).iter('node'):
    if sys.argv[2] in (n.get('text'), n.get('content-desc')):
        a = list(map(int, re.findall(r'\d+', n.get('bounds')))); print((a[0] + a[2]) // 2, (a[1] + a[3]) // 2); break
else: sys.exit(1)
PY
    ) || return 1
    adb shell input tap $p; sleep 3
}
said() { grep -qF "$1" "$w/link.log"; }

echo 'KERNEL=="kvm", GROUP="kvm", MODE="0666", OPTIONS+="static_node=kvm"' | sudo tee /etc/udev/rules.d/99-kvm.rules > /dev/null; sudo udevadm control --reload-rules; sudo udevadm trigger --name-match=kvm
image="system-images;android-35;google_apis;x86_64"
export ANDROID_AVD_HOME="$w/avd"; mkdir -p "$w/avd" # its two tools look in different places by themselves
(yes 2> /dev/null || true) | sdkmanager --install "$image" emulator platform-tools > "$w/sdk.log" 2>&1
echo no | avdmanager create avd -n phone -k "$image" -d pixel_6 --force > "$w/avd.log" 2>&1 || tail -5 "$w/avd.log"
emulator -avd phone -no-window -gpu swiftshader_indirect -no-snapshot -no-audio -no-boot-anim -memory 3072 > "$w/emulator.log" 2>&1 &
timeout 120 adb wait-for-device; until_ 200 sh -c '[ "$(adb shell getprop sys.boot_completed | tr -d "\r")" = 1 ]' || { echo "FAIL  the phone starts"; tail -20 "$w/emulator.log"; exit 1; }
adb shell settings put global window_animation_scale 0; adb shell settings put global transition_animation_scale 0; adb shell settings put global animator_duration_scale 0; adb shell input keyevent 82

mkdir -p "$w/pc/Documents" "$w/pc/Pictures"; echo "hello from the computer" > "$w/pc/Documents/notes.txt"; head -c 40000000 /dev/urandom > "$w/big.bin"; cp "$w/big.bin" "$w/pc/Documents/film.bin"
SERENE_LINK_PHONE=127.0.0.1:47812 "$link" "$w/pc" 10.0.2.2 > "$w/link.log" 2>&1 &
sleep 1; adb forward tcp:47812 tcp:47812 > /dev/null
adb install -r "$apk" > /dev/null; expect 'the app installs' $?
adb shell monkey -p $pkg -c android.intent.category.LAUNCHER 1 > /dev/null 2>&1; sleep 6; shot 1-welcome
adb shell appops set $pkg MANAGE_EXTERNAL_STORAGE allow; adb shell pm grant $pkg android.permission.POST_NOTIFICATIONS; adb shell dumpsys deviceidle whitelist +$pkg > /dev/null; adb shell cmd notification allow_dnd $pkg
until_ 90 adb shell ping -c 1 -W 1 10.0.2.2; expect "the phone's network is up" $?
adb shell "am start -a android.intent.action.VIEW -d '$(cat "$w/pc/pair.txt")' $pkg" > /dev/null
until_ 40 said 'online: true'; expect 'the phone pairs with the code and connects' $?
[[ $bad == 0 ]] || { shot 2-not-paired; tail -5 "$w/link.log"; adb logcat -d -s Serene:I AndroidRuntime:E ActivityManager:E | tail -60; exit 1; } # nothing after this can work
until_ 15 said 'battery: Some('; expect 'it says how full its battery is' $?; sleep 2; shot 2-home

at=http://127.0.0.1:47813; me="serene:$(cat "$w/pc/link/local.txt")"; dav() { curl -sS -u "$me" --max-time 150 "$@"; }
until_ 20 sh -c "curl -s -u '$me' -X PROPFIND -H 'Depth: 1' $at/ | grep -q Download"; expect "the phone's folders are open" $?
dav -X PROPFIND -H 'Depth: 1' $at/ | tr '>' '>\n' | grep -i href | head -20
dav -T "$w/big.bin" $at/Download/film.bin -o /dev/null; dav $at/Download/film.bin -o "$w/back.bin"; cmp -s "$w/big.bin" "$w/back.bin"; expect 'a big file goes there and comes back the same' $?
(sleep 0.4; adb shell svc wifi disable; sleep 6; adb shell svc wifi enable) & dav --limit-rate 12M $at/Download/film.bin -o "$w/again.bin"; cmp -s "$w/big.bin" "$w/again.bin"; expect 'a copy goes on after the Wi-Fi was away' $?; wait $!
[[ $(dav -o /dev/null -w '%{http_code}' -X MOVE -H "Destination: $at/Download/kino%20b.bin" -H 'Overwrite: F' $at/Download/film.bin) == 201 ]] && adb shell ls /sdcard/Download | grep -q 'kino b.bin'; expect 'a file is renamed' $?
[[ $(dav -o /dev/null -w '%{http_code}' -X MKCOL $at/Download/new/) == 201 && $(dav -o /dev/null -w '%{http_code}' -X DELETE $at/Download/new/) == 204 ]]; expect 'a folder is made and deleted' $?
[[ $(curl -s -o /dev/null -w '%{http_code}' $at/) == 401 ]]; expect 'nobody without the password' $?
! timeout 5 openssl s_client -connect 127.0.0.1:47812 < /dev/null 2> /dev/null | grep -q 'HTTP'; expect 'nobody without the certificate' $?

dav -T "$w/pc/Documents/notes.txt" "$at/Download/Trip%20to%20Rome.txt" -o /dev/null; dav "$at/_serene/search?q=rome%20trip" | tee -a "$w/link.log" | grep -q '"/Download/Trip to Rome.txt"\|Download\\/Trip to Rome'; expect "the search finds the phone's files" $?
until_ 60 sh -c "tail -3 '$w/link.log' | grep -q 'online: true' || adb shell dumpsys notification | grep -q 'Connected to'"
own() { dav -X POST -d "$2" $at/_serene/$1 -o /dev/null -w '%{http_code}'; }
there() { [[ $(own tell '{"t":"clip","text":"https://example.com/page"}') == 200 ]]; }; until_ 60 there; until_ 10 sh -c 'adb shell dumpsys notification --noredact | grep -q "Carry on here"'; expect 'a copied address is offered on the phone' $?
[[ $(own ring '{}') == 200 ]] && until_ 10 sh -c 'adb shell dumpsys notification --noredact | grep -q "Here I am"'; expect 'the phone rings when it is looked for' $?
adb shell am start -n $pkg/.ShareActivity -a android.intent.action.SEND -t text/plain --es android.intent.extra.TEXT "'a shared text'" > /dev/null; until_ 15 said 'clip a shared text'; expect 'a shared text is on the clipboard of the computer' $?
adb shell mkdir -p /sdcard/DCIM/Camera; adb push "$shots/2-home.png" /sdcard/DCIM/Camera/IMG_1.png > /dev/null; adb shell content call --uri content://media --method scan_volume --arg external_primary > /dev/null 2>&1; adb shell am broadcast -a android.intent.action.MEDIA_SCANNER_SCAN_FILE -d file:///sdcard/DCIM/Camera/IMG_1.png > /dev/null
sleep 8; ! test -e "$w/pc/Photos/IMG_1.png"; expect 'a new photo stays on the phone' $?
until_ 60 grep -q '/DCIM/Camera/IMG_1.png' "$w/pc/link/phone-files.txt"; expect 'and is in the list the computer keeps' $?
dav -o "$w/small.jpg" "$at/_serene/thumb?p=%2FDCIM%2FCamera%2FIMG_1.png"; [[ $(head -c 2 "$w/small.jpg" | od -An -tx1 | tr -d ' ') == ffd8 ]]; expect 'with a small picture of it' $?
# the app was ended, by its owner or by Android
adb shell am force-stop $pkg; sleep 2; adb shell am start -n $pkg/.MainActivity > /dev/null; until_ 40 there; expect 'it connects again after it was ended' $?

size=$(adb shell wm size | grep -oE '[0-9]+x[0-9]+' | tail -1); x=${size%x*}; y=${size#*x}; tab() { adb shell input tap $((x * (2 * $1 - 1) / 6)) $((y - 190)); sleep 3; }
adb shell monkey -p $pkg -c android.intent.category.LAUNCHER 1 > /dev/null 2>&1; sleep 10 # Android's own box about a copied text lies over the tabs for a few seconds
tab 2; shot 3-files; tap Documents; shot 4-folder
tab 3; shot 5-remote; adb shell input swipe $((x / 3)) $((y / 4)) $((x / 2)) $((y / 3)) 300; adb shell input tap $((x / 2)) $((y / 4)); until_ 10 said 'input u l'; expect 'the touchpad moves and clicks' $?
said 'input m '; expect 'and says how far' $?
tab 1; shot 6-home-later
# the helper with the rights of Android's shell, as the computer starts it over wireless debugging: a text copied in an app is there by itself
word=$(dav "$at/_serene/helper" | sed 's/.*"word":"\([0-9a-f]*\)".*/\1/')
adb shell "(CLASSPATH=\$(pm path $pkg | sed 's/^package://') setsid app_process / $pkg.Shell $word > /data/local/tmp/serene.log 2>&1 &)"
until_ 20 sh -c "curl -s -u '$me' $at/_serene/helper | grep -q '\"running\":true'"; expect 'the helper starts and the app knows it' $?; adb shell cat /data/local/tmp/serene.log | tail -5
# keys are lost while the keyboard opens: again until Android shows its box about a copied text, and only until then
copied() { for _ in 1 2 3 4 5; do sleep 2; adb shell input keycombination 113 29; sleep 1; adb shell input keycombination 113 31; sleep 1; adb shell dumpsys window windows | grep -q ClipboardOverlay && return; done; echo 'Android shows no copied text'; }
tab 3; tap 'Type on the PC'; adb shell input text copiedbyhand; copied; until_ 10 said 'clip copiedbyhand'; expect 'a text copied on the phone is on the computer without a tap' $?; shot 8-copied
own tell '{"t":"clip","text":"from the computer"}' > /dev/null; sleep 3; ! said 'clip from the computer'; expect 'what came from the computer is not sent back' $?
adb shell input keyevent 4

# the Wi-Fi for when the phone is beside the computer: the helper knows the networks and changes to one
net=$(adb shell cmd wifi status | sed -n 's/^Wifi is connected to "\(.*\)".*/\1/p' | tr -d '\r' | head -1); echo "the emulator's Wi-Fi: '$net'"; adb shell cmd wifi list-networks; adb shell cmd wifi list-scan-results | head -5
adb shell pm grant $pkg android.permission.BLUETOOTH_CONNECT; adb shell monkey -p $pkg -c android.intent.category.LAUNCHER 1 > /dev/null 2>&1; sleep 8
tab 1; tap Settings; expect 'the settings open from the first page' $?; shot 9-options; adb shell input swipe $((x / 2)) $((y * 3 / 4)) $((x / 2)) $((y / 4)) 300; sleep 2; shot 9-options-below
tap 'Wi-Fi beside your PC'; sleep 2; shot 10-networks; tap "$net"; expect 'the app lists the networks the phone knows' $?; shot 11-chosen
adb shell "CLASSPATH=\$(pm path $pkg | sed 's/^package://') app_process / $pkg.Shell wifi '$net'" | tee "$w/wifi.txt"; grep -q '"done":"changed"' "$w/wifi.txt"; expect 'the helper changes the Wi-Fi' $?
until_ 40 sh -c "adb shell cmd wifi status | grep -q 'connected to \"$net\"'"; expect 'and the phone is in it' $?; until_ 60 there; expect 'and connects to the computer again' $?

# Android's own debugging over the Wi-Fi, for the helper: the app finds its port
adb shell settings put global adb_wifi_enabled 1; sleep 4; echo "wireless debugging: $(adb shell settings get global adb_wifi_enabled | tr -d '\r'), the app says $(dav "$at/_serene/debugging")"

# the app that also shows messages and calls
full="$(dirname "$apk")/Serene-full.apk"
if [[ -f $full ]]; then
    adb install -r "$full" > /dev/null; expect 'the full app takes the place of the other' $?
    adb shell cmd notification allow_listener $pkg/dev.serene.phone.Notices; adb shell monkey -p $pkg -c android.intent.category.LAUNCHER 1 > /dev/null 2>&1; sleep 8
    adb shell "cmd notification post --style messaging --conversation Ada --message Ada:Dinner_at_eight tag1 text"; until_ 20 said 'Dinner_at_eight'; expect 'a message of the phone is told to the computer' $?
    shot 7-full
    # the owner says that this app stays on the phone
    tab 1; tap Settings; tap 'Notifications on the PC'; sleep 3; shot 12-apps; tap 'Shell'; adb shell input tap $((x * 88 / 100)) $(python3 -I -c "import re,sys; s=open(sys.argv[1]).read(); a=re.search(r'text=\"Shell\".*?bounds=\"\[\d+,(\d+)\]\[\d+,(\d+)\]', s); print((int(a[1])+int(a[2]))//2)" "$w/ui.xml"); sleep 1; shot 13-muted
    adb shell "cmd notification post --style messaging --conversation Ada --message Ada:Quiet_please tag2 text"; sleep 6; ! said 'Quiet_please'; expect 'an app that stays on the phone is not told' $?
fi
adb logcat -d -s Serene:I AndroidRuntime:E | tail -60 > "$shots/phone.log"; cp "$w/link.log" "$shots/pc.log"; ! grep -q "FATAL EXCEPTION" "$shots/phone.log"; expect 'nothing crashed' $?
exit $bad
