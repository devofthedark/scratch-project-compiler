// Two scripts at once in a function that gives its own list to another one, which has to be the list of that script.
// expect: one = 321, two = 654321
num one = 0;
num two = 0;
fn put(num[] list, num value) { add(list, value); }
fn digits(num[] list) -> num {
    let result = 0;
    for (let i = 0; i < length(list); i++) { result = result * 10 + list[i]; }
    return result;
}
fn count_down(num n) -> num {
    num[] own = [];
    for (let i = n; i > 0; i -= 1) { put(own, i); }
    return digits(own);
}
on started { one = count_down(3); }
on started { two = count_down(6); }
