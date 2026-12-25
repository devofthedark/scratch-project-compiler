num[][] grid = [[1, 2], [3]];
on started {
    let a = grid[1][0];
    grid[0][1] = 5;
    grid[a][0] += 2;
    let n = length(grid) + length(grid[0]);
}
