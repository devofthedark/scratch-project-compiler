// Every display has the place and style that the script gives it.
// expect: displays = best large 100.5 0|dog default  |names list 10 60 120 200|score slider 0 0 -5 10 whole|size.width default 480 360|speed slider 5 335 0 1 any, shown = names []|score 3
let score = 3;
let best = 0;
let dog = 0;
str[] names = [];
struct Size { num width; num height; }
let size = Size(1, 2);
const LEFT = -240;

on started {
    show(score, x: LEFT, y: 180, min: -5, max: 10);
    show(names, x: -230, y: 120, width: 120, height: 200);
}

on key_pressed("a") {
    show(best, x: -139.5, y: 180, large: true);
    show(best);
    show(dog);
    show(size.width, x: 240, y: -180);
}

//// sprite cat
let speed = 0;
on clicked { show(speed, x: -235, y: -155, min: 0.0, max: 1); }
