TREE = "#"
SIDES_PER_SQUARE = 4


def parse_input(path):
    with open(path, "r") as f:
        return f.read().split()


def find_trees(forest_map):
    trees = set()
    for row in range(len(forest_map)):
        for col in range(len(forest_map[row])):
            if forest_map[row][col] == TREE:
                trees.add((row, col))

    return trees


def count_squares(forest_map):
    trees = find_trees(forest_map)
    max_side = max(len(forest_map), len(forest_map[0]))

    squares = 0
    for top_row, left_col in trees:
        for side in range(1, max_side):
            top_right = (top_row, left_col + side)
            bottom_left = (top_row + side, left_col)
            bottom_right = (top_row + side, left_col + side)
            if top_right in trees and bottom_left in trees and bottom_right in trees:
                squares += 1

    return squares


def count_rotated_squares(forest_map):
    trees = find_trees(forest_map)

    sides_found = 0
    for first in trees:
        for second in trees:
            if first == second:
                continue

            rows_down = second[0] - first[0]
            cols_right = second[1] - first[1]
            third = (first[0] + cols_right, first[1] - rows_down)
            fourth = (second[0] + cols_right, second[1] - rows_down)
            if third in trees and fourth in trees:
                sides_found += 1

    return sides_found // SIDES_PER_SQUARE


if __name__ == "__main__":
    forest_map = parse_input("input.txt")

    print(count_squares(forest_map))
    print(count_rotated_squares(forest_map))
