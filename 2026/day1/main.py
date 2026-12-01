import argparse

def parse_input(path):
    with open(path, 'r') as f:
        return [int(line.strip()) for line in f.readlines()]


def part1_and_part2(input):
    counter = {}
    for i in range(len(input)):
        counter[input[i]] = counter.get(input[i], 0) + 1

    counter_sorted = sorted(counter.items(), key=lambda x: x[1], reverse=True)
    first_three = counter_sorted[:3]
    last_three = counter_sorted[-3:]
    return first_three[0][0] * first_three[1][0] * first_three[2][0], last_three[0][0] * last_three[1][0] * last_three[2][0]


if __name__ == "__main__":
    argument_parser = argparse.ArgumentParser(description="Advent of Code 2026 - Day 1")
    argument_parser.add_argument("input", type=str, help="Path to the input file")
    args = argument_parser.parse_args()
    input = parse_input(args.input)
    print(part1_and_part2(input))