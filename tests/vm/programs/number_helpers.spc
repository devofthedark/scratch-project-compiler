// expect: places = 3.14 3 1200 -2.35 0.3 1235, clamped = 5 0 10 0, signs = 1 -1 0 0, angles = 45 135 -135 -45 90 -90 0 180 0, faced = 90, up = 0, named = 7, own = 3
let places = ""; let clamped = ""; let signs = ""; let angles = ""; let faced = 0; let up = 1; let named = 0; let own = 0;
fn at(num y, num x) -> str { return str(round(atan2(y, x), 6)) + " "; }
fn clamp(num a, num b) -> num { return a + b; }
on started {
    num pi_digits = 3.14159;
    num sum = 0.1;
    sum += 0.2;
    places = str(round(pi_digits, 2)) + " " + str(round(pi_digits, 0)) + " " + str(round(1234, -2)) + " " + str(round(-2.346, 2))
        + " " + str(round(sum, 5)) + " " + str(round(1234.56, 0));
    clamped = str(clamp(5, 0, 10)) + " " + str(clamp(-5, 0, 10)) + " " + str(clamp(50, 0, 10)) + " " + str(clamp(0, 0, 0));
    signs = str(sign(0.5)) + " " + str(sign(-20)) + " " + str(sign(0)) + " " + str(sign(1 - 1));
    angles = trim(at(1, 1) + at(1, -1) + at(-1, -1) + at(-1, 1) + at(2, 0) + at(-2, 0) + at(0, 3) + at(0, -3) + at(0, 0));
    faced = atan2(10, 0);
    up = atan2(0, 10);
    named = clamp(9, highest: 7, lowest: 1);
    own = clamp(1, 2);
}
