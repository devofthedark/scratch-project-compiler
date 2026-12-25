// The name of an enum is also a list of its values.
// expect: count = 4, last = winter, number = 2, item = summer, cycle = autumn winter spring summer, back = winter, order = true false true true false, known = true, picked = true, all = spring/summer/autumn/winter, deck = spring summer autumn winter|4, shuffled = true, sorted = spring summer summer winter, cards = 2 9 5 7, methods = 4 3, has = true, start = spring summer autumn winter, cat.seen = 4 1 autumn true, cat.own = 2 big small, cat.sizes_sorted = big small small
enum Season { spring, summer, autumn, winter }
struct Card { num points; Season season; }
const COUNT = length(Season);
const LAST = Season[COUNT - 1];
const Season[] ALL = Season;
let count = 0; let last = Season.spring; let number = 0; let item = Season.spring; let cycle = ""; let back = Season.spring;
let order = ""; let known = Season.spring < Season.winter; let picked = true; let all = ""; let deck = "";
let shuffled = false; let sorted = ""; let cards = ""; let methods = ""; let has = false;
Season[] beginning = Season;
let start = "";
fn after(Season season) -> Season { return Season[(index_of(Season, season) + 1) % length(Season)]; }
fn text(Season[] list) -> str { return join(list, " "); }
on started {
    count = COUNT;
    last = LAST;
    let season = Season.summer;
    season = after(season);
    number = index_of(Season, season);
    let place = 1;
    item = Season[place];
    for (let one in Season) { cycle += str(after(after(one))) + " "; }
    cycle = trim(cycle);
    back = after(Season.autumn);
    order = "${season > Season.summer} ${season < Season.summer} ${season >= Season.autumn} ${Season.spring <= season} ${after(season) < season}";
    repeat (20) {
        let one = random_item(Season);
        if (!contains(Season, one)) { picked = false; }
    }
    all = join(Season, "/");
    Season[] copy = Season;
    deck = "${text(copy)}|${length(copy)}";
    shuffle(copy);
    sort(copy);
    shuffled = text(copy) == text(Season);
    let mixed = [Season.winter, Season.summer, Season.spring, Season.summer];
    sort(mixed);
    sorted = text(mixed);
    let hand = [Card(7, Season.winter), Card(2, Season.spring), Card(5, Season.autumn), Card(9, Season.summer)];
    sort(hand.season);
    cards = join(hand.points, " ");
    methods = "${Season.length()} ${Season.index_of(Season.winter)}";
    has = ALL.contains(season);
    start = text(beginning);
}
//// sprite cat
enum Size { big, small }
let seen = ""; let own = ""; let sizes_sorted = "";
on started {
    let season = after(Season.spring);
    seen = "${length(Season)} ${index_of(Season, season)} ${after(season)} ${season < Season.winter}";
    own = "${length(Size)} ${join(Size, " ")}";
    let sizes = [Size.small, Size.big, Size.small];
    sort(sizes);
    sizes_sorted = join(sizes, " ");
}
