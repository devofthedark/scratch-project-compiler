// Whole powers are exact. The others are close.
// expect: a = 8, exact = true, b = 4, c = -8, d = 1, e = 0.125, f = 3, g = 0, h = NaN, i = 1267650600228229401496703205376, j = Infinity, l = 100, m = 6
on started {
    let a = pow(2, 3);
    let exact = pow(2, 3) == 8 && pow(10, 2) == 100 && pow(3, 5) == 243;
    let b = pow(-2, 2);
    let c = pow(-2, 3);
    let d = pow(0, 0);
    let e = pow(2, -3);
    let f = pow(9, 0.5);
    let g = pow(0, 2.5);
    let h = pow(-8, 0.5);
    let i = pow(2, 100);
    let j = pow(0, -1);
    let l = pow(pow(10, 1), 2);
    let result = 6;
    let m = result;
}
