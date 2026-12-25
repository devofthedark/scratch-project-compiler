struct Point { num x; } struct Pet { Point at; } Pet[] pets = [Pet(Point(1))];
on started { sort(pets.at); }
