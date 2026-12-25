// expect: seen = 12, state = won, over = 1, cat.x = 12, cat.name = won 3, cat.later = 9, sum = 6, rounds = 2, dog.later = 4
struct P { num x; num y; }
const SPEED = 4;
const START = P(1, 2);
const MSG = "a" + "b";
enum State { menu, playing, won }
let state = State.menu; let seen = 0; let over = 0; let sum = 0; let rounds = 0;
fn next(State s, num step = SPEED) -> State { seen += step; switch (s) { case State.menu { return State.playing; } else { return State.won; } } }
on started {
    forever {
        switch (state) {
            case State.menu { state = next(state); }
            case State.playing { state = next(state, SPEED * 2); }
            case State.won { break; }
        }
        rounds++;
    }
    over++;
    for (let p in [START, P(1, 2)]) { sum += p.x * p.y + 1; }
}
//// sprite cat
const OWN = SPEED * 3;
let name = ""; let later = 0;
on started { while (over == 0) { } set_xpos(OWN); send(MSG, state, START); }
on received(MSG, State s, P p) { name = str(s) + " " + str(p.x + p.y); later = OWN - p.x * 3; }
//// sprite dog
const OWN = START.x + 3;
let later = 0;
on started { later = OWN; }
