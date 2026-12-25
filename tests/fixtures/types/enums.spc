enum State { menu, playing, won }
let state = State.menu;
State[] log = [];
fn next(State from) -> State {
    if (from == State.menu) { return State.playing; }
    return State.won;
}
on started {
    state = next(state);
    if (state != State.won) { say(state); }
    add(log, state);
    let has = contains(log, State.menu);
    say("now " + str(state));
}
