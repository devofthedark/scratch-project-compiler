// Two events that are about a number. Functions that wait get a copy for each event.
let late = false;
fn blink(num times) { for (let i = 0; i < times; i++) { sleep(0.5); } }
on started { say("Go"); }
on timer_above(2.5) { late = true; blink(1); }
on timer_above(10) { blink(2); reset_timer(); }
on loudness_above(50) { blink(3); }
