on started { let a = even(4); }
fn even(num n) -> bool { if (n == 0) { return true; } return odd(n - 1); }
fn odd(num n) -> bool { if (n == 0) { return false; } return even(n - 1); }
