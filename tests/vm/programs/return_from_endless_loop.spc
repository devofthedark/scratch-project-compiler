// expect: a = 11, b = 11, c = 9, d = 5, e = 6, f = 120, g = Pair(3; 9), h = 1|2|3, after = 1
struct Pair { num n; num square; }
let a = 0; let b = 0; let c = 0; let d = 0; let e = 0; let f = 0; let g = ""; num[] h = []; let after = 0;

fn next_prime(num n) -> num {
    forever {
        n++;
        let is_prime = true;
        for (let i = 2; i < n; i++) {
            if (n % i == 0) { is_prime = false; break; }
        }
        if (!is_prime) { continue; }
        return n;
    }
}
fn at_once(num n) -> num [no_refresh] {
    while (1 < 2) {
        n++;
        if (n > 10) { return n; }
    }
}
fn square_from(num first) -> num {
    for (let i = first; true; i++) {
        if (i % 3 == 0) { return i * i; }
    }
}
fn first_round(num n) -> num {
    do { return n; } while (n > 0);
}
fn count_up(num last) -> num {
    let i = 0;
    do { i++; if (i > last) { return i; } } while (true);
}
fn factorial(num n) -> num {
    let factor = n;
    forever {
        if (n <= 1) { return 1; }
        let rest = factorial(n - 1);
        return factor * rest;
    }
}
fn pair(num limit) -> Pair {
    let i = 0;
    forever { i++; if (i * i >= limit) { return Pair(i, i * i); } }
}
fn numbers(num count) -> num[] {
    num[] all = [];
    forever {
        if (length(all) == count) { return all; }
        add(all, length(all) + 1);
    }
}
on started {
    a = next_prime(7);
    b = at_once(3);
    c = square_from(1);
    d = first_round(5);
    e = count_up(5);
    f = factorial(5);
    g = replace(str(pair(8)), ",", ";");
    h = numbers(3);
    after = 1;
}
