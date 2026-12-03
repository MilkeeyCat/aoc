#include <algorithm>
#include <array>
#include <fstream>
#include <iostream>
#include <sstream>

int main() {
	std::ifstream File("./input");
	std::ostringstream Buf;

	Buf << File.rdbuf();

	const std::string Contents = Buf.str();
	const size_t InputSize = Contents.find('\n');
	size_t Result = 0;

	for(size_t Y = 0; Y < InputSize - 1; ++Y) {
		for(size_t X = 0; X < InputSize - 1; ++X) {
			for(size_t Size = 1; Size < std::min(InputSize - X, InputSize - Y); ++Size) {
				for(size_t Skew = 0; Skew < Size; ++Skew) {
					std::array<size_t, 4> Points = {
						(Y * InputSize) + Y + X + Skew,
						((Y + Skew) * InputSize) + (Y + Skew) + X + Size,
						((Y + Size - Skew) * InputSize) + (Y + Size - Skew) + X,
						((Y + Size) * InputSize) + (Y + Size) + X + Size - Skew,
					};

					if(std::all_of(Points.begin(), Points.end(), [&](auto Point) { return Contents[Point] == '#'; })) {
						++Result;
					}
				}
			}
		}
	}

	std::cout << Result << "\n";
}
