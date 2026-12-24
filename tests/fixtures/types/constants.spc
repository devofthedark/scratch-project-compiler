// Calculations with written-out values are done by the compiler, but only if Scratch would get exactly the same.
fn seconds(num days) -> num { return days * 60 * 60 * 24; }
on started {
    let a = 60 * 60 * 24;
    a = seconds(2) + a * (1 + 2);
    a = -9 % 5 + floor(7 / 2) + round(-2.5) + ceil(0.5) + sqrt(16) + abs(2 - 5);
    // Not all of it is known.
    a = 2 * 3 * a * 2 * 3;
    // Infinity, "not a number" and negative zero cannot be written out, and browsers can differ on `sin`.
    a = 1 / 0;
    a = 0 * -1 + sqrt(-1);
    a = sin(10 + 20);
    // `say` rounds a result, but not a written-out number.
    say(5 / 2);
    say(2.5);
    switch_costume(1 + 1);
    switch_costume(2);
    let b = 1 < 2 && a > 3;
    b = a > 3 || 2 >= 2;
    b = !(1 == 2) == b;
    // These always or never run.
    if (1 > 2) { a = 1; } else { a = 2; }
    if (true) { a = 3; }
    if (false) { a = 4; }
    while (2 < 1) { a = 5; }
    for (let i = 0; i < 2 * 5; i++) { a++; }
    if (true) { return; }
    a = 6;
}
