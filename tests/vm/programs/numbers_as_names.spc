// The number of a costume, backdrop or sound counts from the first one, even if another one has that number as its name.
// costumes: 1.svg, 2.svg, cat/1.svg, cat/2.svg
// sounds: cat/0.wav, cat/1.wav, cat/2.wav
// expect: cat.costumes = 1|1|1|1|1|2|2|2|2|2|2, cat.backdrops = 1|1|2|2, played = 1|/1|1|/1|2|/2|2|/2
//// sprite cat
let top = 2;
let list = [2];
str[] costumes = [];
str[] backdrops = [];
fn wear(num number) { switch_costume(number); add(costumes, costume_name()); switch_costume("costume1"); }
fn show(num number) { switch_backdrop(number); add(backdrops, backdrop_name()); }
on started {
    switch_costume(2); add(costumes, costume_name());
    switch_costume(top); add(costumes, costume_name());
    wear(2);
    wear(list[0]);
    wear(1 + 1);
    switch_costume("2"); add(costumes, costume_name());
    let name = "2";
    switch_costume(name); add(costumes, costume_name());
    // `str` makes it a name, also if Scratch still has a number.
    let digit = 1;
    digit++;
    switch_costume(str(digit)); add(costumes, costume_name());
    switch_costume(str(1 + 1)); add(costumes, costume_name());
    name = str(digit);
    switch_costume(name); add(costumes, costume_name());
    switch_costume(letter_of(0, str(digit * 11))); add(costumes, costume_name());
    show(2);
    switch_backdrop(top); add(backdrops, backdrop_name());
    switch_backdrop("2"); add(backdrops, backdrop_name());
    switch_backdrop(str(digit)); add(backdrops, backdrop_name());
    play_sound_and_wait(2);
    play_sound_and_wait(top);
    play_sound_and_wait("2");
    play_sound_and_wait(str(digit));
}
