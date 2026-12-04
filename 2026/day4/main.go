package main

import (
	"fmt"
	"os"
	"strings"
)

func main() {
	contents, err := os.ReadFile("./input")
	if err != nil {
		panic(err)
	}

	fmt.Println("part 1:", part1(string(contents)))
	fmt.Println("part 2:", part2(string(contents)))
}

func findSeq(barcode string) int {
outer:
	for groupSize := 1; groupSize < len(barcode); groupSize++ {
		line := []rune(barcode + strings.Repeat("?", (groupSize-len(barcode)%groupSize)%groupSize))
		group := []rune(strings.Repeat("?", groupSize))

		for i := 0; i < len(line)/groupSize; i++ {
			newGroup := line[i*groupSize : (i+1)*groupSize]

			for j := 0; j < groupSize; j++ {
				switch {
				case group[j] == '?':
					group[j] = newGroup[j]

				case newGroup[j] == '?' || group[j] == newGroup[j]:

				default:
					continue outer
				}
			}
		}

		return groupSize
	}

	return len(barcode)
}

func part1(contents string) int {
	var result int

	for barcode := range strings.Lines(contents) {
		barcode = strings.TrimRight(barcode, "\n")
		result += findSeq(barcode)
	}

	return result
}

func part2(contents string) int {
	barcode := strings.ReplaceAll(contents, "\n", "")

	return findSeq(barcode)
}
