#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

int main() {
	FILE *file = fopen("./input", "r");

	fseek(file, 0, SEEK_END);

	size_t size = ftell(file) - 1;

	rewind(file);

	char *program = malloc(size);

	fread(program, 1, size, file);

	char waypoints[] = {'r', 'o', 'y', 'g', 'b', 'v'};
	size_t occurences[] = {
		['r'] = 0,
		['o'] = 0,
		['y'] = 0,
		['g'] = 0,
		['b'] = 0,
		['v'] = 0,
	};
	size_t non_empty_waypoints = 0;

	for(size_t i = 0; i < size; ++i) {
		if(occurences[program[i]] == 0) {
			++non_empty_waypoints;
		}

		++occurences[program[i]];
	}

	uint8_t current = 0;
	size_t distance = 0;

	for(; non_empty_waypoints > 0; --non_empty_waypoints) {
		uint8_t previous = current;

		while(occurences[waypoints[current]] == 0) {
			current = (current + sizeof(waypoints) - 1) % sizeof(waypoints);
		}

		size_t first = (current > previous) ? (current - previous) : (sizeof(waypoints) - (previous - current));

		if(first == 0) {
			first = sizeof(waypoints);
		}

		distance += first + (occurences[waypoints[current]] - 1) * sizeof(waypoints);
		occurences[waypoints[current]] = 0;
	}

	printf("%zu\n", distance);
}
