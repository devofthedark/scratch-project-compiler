struct Point { num x; num y; } struct Pet { Point at; str name; } Pet[] pets = [];
on started { add(pets.at.x, 5); }
