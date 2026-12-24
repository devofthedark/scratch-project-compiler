// Only the library functions that are used become custom blocks, and their variables keep out of the way.
fn abs(num n) -> num { return n; }
on started {
    let result = pow(2, 3);
    let a = abs(result) + floor(result);
}
