BASE_STRING="roygbv"


def run_program(program_str):
    current_position = BASE_STRING[0]
    travel_cost = 0
    for i in program_str:
        next_waypoint = i
        if current_position == next_waypoint:
            turn_travel_cost = 6
        else:
            current_position_index = BASE_STRING.index(current_position)
            next_waypoint_index = BASE_STRING.index(next_waypoint)
            turn_travel_cost = abs(current_position_index - next_waypoint_index)
            if current_position_index > next_waypoint_index:
                turn_travel_cost = 6 - turn_travel_cost

        travel_cost += turn_travel_cost
        current_position = next_waypoint

    return travel_cost

def optimize_program(program_str):
    color_counts = {color: 0 for color in BASE_STRING}
    for color in program_str:
        color_counts[color] += 1

    new_program_str = ""

    # We reorder it to maximize between color jumps
    for color in BASE_STRING[0] + BASE_STRING[1:][::-1]:
        new_program_str += color * color_counts[color]

    return new_program_str


if __name__ == "__main__":
    with open("input.txt", "r") as f:
        program_str = f.read().strip()

    print(run_program(program_str))
    print(run_program(optimize_program(program_str)))