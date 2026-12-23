// expect: cat.ended = 1, cat.rounds = true, cat.after = 0, late = 0
let late = 0;
on received("stop") { stop_all(); }
on started { while (true) { } }
on received("never") { late = 1; }
//// sprite cat
let ended = 0;
let rounds = false;
let after = 0;
let n = 0;
on started { while (true) { n = n + 1; rounds = n > 0; } }
on received("go") {
    stop_other_scripts();
    let seen = n;
    sleep(0);
    if (n == seen) { ended = ended + 1; }
    send_and_wait("stop");
    after = 1;
    send("never");
}
on started { sleep(0); sleep(0); send("go"); }
