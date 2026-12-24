struct Point { num x; num y; }
struct Pet { str name; Point at; }
on started {
    let pet = Pet("Bo", Point(1, 2));
    let shown = str(pet.at);
    // These take a struct as it is.
    say(pet);
    think_for(pet.at, 2);
}
