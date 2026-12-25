// Waits for the scripts of the new backdrop, which `switch_backdrop` does not.
// costumes: night.svg
// expect: order = night|after
str[] order = [];

on started {
    switch_backdrop_and_wait("night");
    add(order, "after");
}

on backdrop("night") {
    sleep(0.02);
    add(order, "night");
}
