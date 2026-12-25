// The values wait in variables of the stage. A name that is worked out needs no menu.
let kind = "red";
on started {
    send("hit", 5, true);
    send("won " + kind);
    send(kind);
}
on received("hit", num damage, bool hard) { damage++; }
on received("won red") { }
