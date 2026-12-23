fn count(num n) { if (n > 0) { count(n - 1); } }
on started {
    count(3);
}
