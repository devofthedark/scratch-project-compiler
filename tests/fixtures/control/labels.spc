let distance = 0;

on started {
    outer: while (distance < 100) {
        while (true) {
            distance++;
            if (distance == 90) { break outer; }
            if (distance % 7 == 0) { continue outer; }
        }
    }
    say("done");
}
