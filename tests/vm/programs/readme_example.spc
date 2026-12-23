// expect: c = 117
fn add(num a, num b) -> num {
    return a + b;
}
num c = add(100, add(10, 7));
