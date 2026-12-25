const SPEED = 5;
const DOUBLE = SPEED * 2;
const str HELLO = "Hi " + str(DOUBLE);
struct Point { num x; num y; }
const LEFT = Point(-SPEED, 0);
const MESSAGE = "game" + " over";
let x = DOUBLE + 1;
num[] steps = [SPEED, DOUBLE];
on started {
    const HALF = SPEED / 2;
    say(HELLO);
    x = LEFT.x * HALF;
    turn_right_by(x * DOUBLE);
}
on received(MESSAGE) { say("over"); }
