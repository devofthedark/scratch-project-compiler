// These run when the number is passed, and again only after it has been below it. `slow` is still busy the second time.
// The timer also runs before the project starts.
// actions: timer 21, wait, flag, wait, timer 4, timer 6, timer 9, wait, timer 11, wait, timer 1, timer 6, wait, loudness 50, loudness 51, loudness 80, loudness 20, loudness 90, wait
// expect: fives = 2, tens = 1, loud = 2, slow = 1, early = true, cat.passed = 2, cat.loudest = 80
let fives = 0;
let tens = 0;
let loud = 0;
let slow = 0;
on started { fives = 0; }
on timer_above(5) { fives++; }
on timer_above(10) { tens++; reset_timer(); }
on timer_above(20) { let early = true; }
on loudness_above(50) { loud++; }
on loudness_above(50) { slow++; sleep(0.3); }
//// sprite cat
let passed = 0;
let loudest = 0;
on timer_above(5) { passed++; }
on loudness_above(79.5) { if (loudest == 0) { loudest = loudness(); } }
