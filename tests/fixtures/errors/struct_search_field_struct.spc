struct Point { num x; num y; } struct Pet { Point at; str name; } Pet[] pets = [];
on started { let i = contains(pets.at, 5); }
