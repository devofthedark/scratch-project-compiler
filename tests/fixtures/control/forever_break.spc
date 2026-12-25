let n = 0;
on started {
    forever { n++; if (n > 3) { break; } }
    say("done");
}
