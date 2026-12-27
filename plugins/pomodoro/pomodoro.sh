#!/usr/bin/env bash
# Focus and rest in turns. A najm plugin: it reads and writes JSON, a line each (docs/plugins.md).
# It runs only while a round does. The rest of the time najm shows what plugin.json says.

phase=idle left=0 ends=0
focus=25 rest=5 auto=true dnd=false quiet=false

# Take a number or true/false called $1 out of the line that was read
setting() { [[ $line =~ \"$1\":([0-9]+|true|false) ]] && printf -v "$1" %s "${BASH_REMATCH[1]}"; }
say() { printf '%s\n' "$1"; }

start() {
    phase=$1 left=$((${!1} * 60))
    ends=$((SECONDS + left))
    if [[ $dnd == true && $phase == focus ]]; then
        quiet=true
        "$NAJM" config set notifs.dnd true > /dev/null
    else
        loud
    fi
}
# Only undo what we did
loud() {
    [[ $quiet == true ]] && "$NAJM" config set notifs.dnd false > /dev/null
    quiet=false
}
stop() {
    loud
    exit 0
}
show() {
    printf -v clock '%d:%02d' $((left / 60)) $((left % 60))
    local whole=$((${!phase} * 60)) name=Focus icon=timer other=rest offer="Take a break"
    [[ $phase == rest ]] && name=Break icon=coffee other=focus offer="Back to work"
    local part=$(((whole - left) * 1000 / whole))
    printf -v part '%d.%03d' $((part / 1000)) $((part % 1000))
    say '{"type":"show",
        "tile":{"title":"Pomodoro","subtitle":"'"$name · $clock"'","icon":"'$icon'","active":true,"do":"stop"},
        "bar":{"icon":"'$icon'","label":"'"$clock"'","tint":"primary"},
        "commands":[
            {"name":"Focus","subtitle":"'"$focus"' minutes, then a break","icon":"timer","do":"focus"},
            {"name":"Take a break","subtitle":"'"$rest"' minutes","icon":"coffee","do":"rest"},
            {"name":"Stop the timer","subtitle":"'"$clock left"'","icon":"stop_circle","do":"stop"}],
        "page":{"subtitle":"'"$name"'","rows":[
            {"kind":"text","text":"'"$clock"'","big":true},
            {"kind":"progress","value":'$part'},
            {"kind":"buttons","buttons":[
                {"title":"'"$offer"'","icon":"skip_next","do":"'$other'","strong":true},
                {"title":"Stop","icon":"stop_circle","do":"stop"}]}]}}' | tr -d '\n'
    echo
}

trap stop TERM
while :; do
    if read -r -t 1 line; then
        for s in focus rest auto dnd; do setting $s; done
        # a new length counts from the next round on
        case $line in
            *'"type":"do"'*'"id":"stop"'* | *'"id":"stop"'*'"type":"do"'*) stop ;;
            *'"type":"do"'* | *'"id":"focus"'* | *'"id":"rest"'*)
                [[ $line =~ \"id\":\"(focus|rest)\" ]] && start "${BASH_REMATCH[1]}" ;;
            *'"type":"bye"'*) stop ;;
        esac
    elif (($? <= 128)); then
        stop # nobody is there any more
    fi
    # it was started for something else than a round, like a look at its page
    [[ $phase == idle ]] && { [[ $line == *'"type":"hello"'* ]] && continue; stop; }

    left=$((ends - SECONDS))
    if ((left <= 0)); then
        if [[ $phase == focus ]]; then
            say '{"type":"notify","title":"Time for a break","body":"'"$rest"' minutes off"}'
            next=rest
        else
            say '{"type":"notify","title":"Back to it","body":"'"$focus"' minutes of focus"}'
            next=focus
        fi
        [[ $auto == true ]] || stop
        start $next
    fi
    show
done
