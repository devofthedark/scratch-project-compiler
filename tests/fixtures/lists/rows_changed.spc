num[][] grid = [];
on started {
    add(grid, [1, 2]);
    add(grid[0], 3);
    remove(grid, 0);
    clear(grid);
    for (let row in grid) { let n = row[0]; }
}
