// expect: a = 6.28, b = 20, c = Hi 5!, d = playing, e = 3, f = 121, g = true, got = 7, list_ok = true, größe = 12, 名前 = x, h = won, big = 150000
/* A comment
   over several lines, * and / too */
const PI2 = 3.14;
const TAU = 2 * PI2;
const SPEED = 5;
const str GREETING = "Hi " + str(SPEED) + "!";
const DOUBLE = SPEED * 4;
const MSG = "game" + " over";
struct Point { num x; num y = SPEED * 2; }
const HOME = Point(SPEED, 1 + 1);
enum State { menu, playing, won }
let a = TAU;
let b = DOUBLE;
let c = GREETING;
let state = State.playing;
let d = "";
let e = 0;
let f = 0;
let g = State.won == State.won && 1 < 2;
let h = "";
let got = 0;
num[] values = [SPEED, SPEED * 2, -SPEED];
State[] states = [State.menu, State.won];
let list_ok = false;
let größe = 12;
str 名前 = "x";
let big = 1.5e5;
fn next(State s) -> State {
    if (s == State.menu) { return State.playing; }
    return State.won;
}
on started {
    d = str(state);
    state = next(state);
    switch (state) {
        case State.menu { e = 1; }
        case State.playing { e = 2; }
        case State.won { e = 3; }
    }
    const LOCAL = 11;
    f = LOCAL * LOCAL;
    list_ok = values[0] + values[1] + values[2] == 10 && states.contains(State.won) && !states.contains(State.playing)
        && index_of(states, State.won) == 1 && HOME.x + HOME.y == 7 && Point(1).y == 10;
    h = str(states[1]);
    send(MSG, 7);
}
on received(MSG, num n) { got = n; }
