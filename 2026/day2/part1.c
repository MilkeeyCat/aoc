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
	uint8_t current = 0;
	size_t distance = 0;

	for(size_t i = 0; i < size; ++i) {
		do {
			current = (current + 1) % sizeof(waypoints);
			++distance;
		} while(waypoints[current] != program[i]);
	}

	printf("%zu\n", distance);
}
