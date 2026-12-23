// expect: count = 60
on started {
    num count = 0;
    num i = 0;
    while (i < 3) {
        num j = 0;
        while (j < 4) {
            num k = 0;
            while (k < 5) { count = count + 1; k = k + 1; }
            j = j + 1;
        }
        i = i + 1;
    }
}
