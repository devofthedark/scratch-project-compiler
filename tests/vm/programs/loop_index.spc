// expect: plain = 0a1b2c, letters = 0x1y, structs = 0Ann1Bo, rows = 0:2;1:1;, bags = 0:1;1:3;, values = 0red1blue, typed = 10, temp = 0516, last = 2
struct Pet { str name; num hp; }
struct Bag { num gold; num[] slots; }
enum Color { red, blue }
let plain = "";
let letters = "";
let structs = "";
let rows = "";
let bags = "";
let values = "";
let typed = 0;
let temp = "";
let last = 0;
let names = ["a", "b", "c"];
let pets = [Pet("Ann", 1), Pet("Bo", 2)];
let grid = [[1, 2], [3]];
let all = [Bag(1, []), Bag(3, [4])];

on started {
    for (let i, name in names) { plain += str(i) + name; last = i; }
    for (let i, letter in "xy") { letters += str(i) + letter; }
    for (let i, pet in pets) { structs += str(i) + pet.name; }
    for (let i, row in grid) { rows += str(i) + ":" + str(length(row)) + ";"; }
    for (let i, bag in all) { bags += str(i) + ":" + str(bag.gold) + ";"; }
    for (let i, color in Color) { values += str(i) + str(color); }
    for (num i, num cell in [5, 6]) { typed += i * cell; }
    typed += 4;
    for (let i, num cell in [5, 6]) { temp += str(i) + str(cell); }
}
