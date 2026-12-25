// expect: hex = 255, big = 1000000, small = 0.001, mixed = 43981, sum = 1010, list = 3, count = 10, half = 2.5
let hex = 0xff;
let big = 1_000_000;
let small = 0.000_1e1;
let mixed = 0XABcd;
const LIMIT = 1_0.5e2;
let sum = 0;
let list = 0;
let count = 0;
let half = 0;

on started {
    sum = 0x3_e8 + 1_0;
    let items = [1, 2, 3];
    list = items[0x2];
    for (let i in 0..0xa) { count++; }
    for (let i in .5..1_0) { half = i; if (i > 2) { break; } }
    if (LIMIT != 1050) { list = -1; }
}
