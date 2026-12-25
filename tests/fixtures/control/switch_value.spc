enum State { idle, running }
let state = State.idle;
let level = 1;

on started {
    let name = switch (level) { case 1 { "easy" } case 2, 3 { "hard" } else { "?" } };
    say(name);
    turn_right_by(switch (state) { case State.idle { 0 } case State.running { 15 } });
    say(switch (round(level)) { case 1 { "a" } else { "b" } });
    // Known in advance.
    say(switch (2) { case 1 { "one" } case 2 { "two" } else { "many" } });
}
