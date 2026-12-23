// expect: total = 5050, i = 101
on started {
    num total = 0;
    num i = 1;
    while (i <= 100) {
        total = total + i;
        i = i + 1;
    }
}
