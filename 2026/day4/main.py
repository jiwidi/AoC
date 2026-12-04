import argparse

UNKNOWN = "?"


def parse_input(path):
    with open(path, "r") as f:
        return f.read().split()


def can_generate_barcode(instructions_length, barcode):
    for index in range(instructions_length):
        known_colors = set(barcode[index::instructions_length]) - {UNKNOWN}
        if len(known_colors) > 1:
            return False

    return True


def find_input_to_generate_barcode(barcode):
    for instructions_length in range(1, len(barcode) + 1):
        if can_generate_barcode(instructions_length, barcode):
            return instructions_length


def part1(input):
    total = 0
    for barcode in input:
        total += find_input_to_generate_barcode(barcode)

    return total


if __name__ == "__main__":
    argument_parser = argparse.ArgumentParser(description="Advent of Code 2026 - Day 4")
    argument_parser.add_argument("input", type=str, help="Path to the input file")
    args = argument_parser.parse_args()
    input = parse_input(args.input)
    print(part1(input))
    input_part_two = "".join(input)
    print(find_input_to_generate_barcode(input_part_two))
