// Every kind of event. The keys work before the project starts, with the first value of `keys`.
// actions: key a, wait, key b, wait, flag, wait, key a, wait, key ArrowUp, wait, click Stage, click cat, wait, click cat
// expect: early = 11, keys = 11, any = 2, clicks = 1, order = 1234, cat.taps = 2, cat.up = true, cat.night = 1
let keys = 10;
let any = 0;
let clicks = 0;
let order = 0;
on key_pressed("a") { keys = keys + 1; }
on key_pressed("b") { send("remember"); }
on key_pressed("any") { any = any + 1; }
on clicked { clicks = clicks + 1; }
on received("remember") { let early = keys; }
on started {
    order = 1;
    // Waits until every script that gets the message is done. Upper and lower case do not matter.
    send_and_wait("Tidy up");
    order = order * 10 + 4;
    switch_backdrop("backdrop1");
}
//// sprite cat
let taps = 0;
let up = false;
let night = 0;
on clicked { taps = taps + 1; }
on key_pressed("up arrow") { up = true; }
on received("tidy up") { order = order * 10 + 2; sleep(0); order = order * 10 + 3; }
on backdrop("backdrop1") { night = night + 1; }
