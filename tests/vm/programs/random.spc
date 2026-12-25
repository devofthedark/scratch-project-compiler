// Limits with a `.` give decimals, as in Scratch.
// expect: whole = true, decimals = true, negative = true, between = true, smallest = -1, largest = 3, circle = 6.283185307179586
let whole = true;
let decimals = false;
let negative = false;
let between = true;
let smallest = 0;
let largest = 0;
let circle = 0;

on started {
    let low = 2;
    let high = 4;
    repeat (50) {
        let roll = random(1, 6);
        if (round(roll) != roll) { whole = false; }
        let part = random(0.0, 1.0);
        if (part > 0 && part < 1) { decimals = true; }
        let below = random(-1.0, 0);
        if (below > -1 && below < 0) { negative = true; }
        let number = random_decimal(low, high);
        if (number < low || number > high || round(number) == number) { between = false; }
    }
    smallest = min(3, -1);
    largest = max(3, -1);
    circle = 2 * pi();
}
