let n = 0;
on started {
    repeat (10) { n++; }
    repeat (n) { if (n > 15) { break; } n += 2; }
    repeat (3) { if (n > 5) { continue; } n--; }
    repeat (2 * 3) { n++; }
    repeat (n * 2) { n++; }
    forever { move_steps(n); }
}
