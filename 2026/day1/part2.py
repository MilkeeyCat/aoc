#!/usr/bin/env python3

from math import prod

def main():
    with open("./input", "r") as file:
        ids = list(map(int, file.read().splitlines()))
        occurences: dict[int, int] = {}

        for id in ids:
            occurences[id] = occurences.get(id, 0) + 1

        sorted_occurences = sorted(occurences.items(), key = lambda item: item[1], reverse = True)
        result = prod(list(map(lambda item: item[0], sorted_occurences[-3:])))

        print(result)

if __name__ == "__main__":
    main()
