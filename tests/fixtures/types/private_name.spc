// `private` is not a keyword, so older scripts can still use the name.
struct Pet { num private; }
num private = 1;
private keep num best = 2;
fn next(num private) -> num { return private + 1; }
on started {
    private = next(best);
    private++;
    let pet = Pet(private: private);
    best = pet.private;
}
