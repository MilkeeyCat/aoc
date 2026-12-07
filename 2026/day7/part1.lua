local function split(input, sep)
	local results = {}

	for str in string.gmatch(input, "([^" .. sep .. "]+)") do
		table.insert(results, str)
	end

	return results
end

local function index_of(table, value)
	for i, v in ipairs(table) do
		if v == value then
			return i
		end
	end

	return nil
end

local function compute_deps(deps, instrs, id)
	local instr = instrs[id]
	local kind = instr.kind

	table.insert(deps, id)

	if kind == "between" then
		compute_deps(deps, instrs, instr.a)
		compute_deps(deps, instrs, instr.b)
	elseif kind == "relative" then
		compute_deps(deps, instrs, instr.from)
	end
end

local function main()
	local file = io.open("./input", "r")
	assert(file ~= nil)
	local content = file:read("a")
	file:close()

	local lines = {}

	for line in content:gmatch("(.-)\r?\n") do
		table.insert(lines, line)
	end

	local instrs = {}

	for _, line in ipairs(lines) do
		local parts = split(line, " ")
		local name = parts[1]

		if index_of(parts, "at") ~= nil then
			local coords = split(parts[4], ",")

			instrs[name] = {
				kind = "at",
				x = tonumber(coords[1]),
				y = tonumber(coords[2]),
			}
		elseif index_of(parts, "between") ~= nil then
			instrs[name] = {
				kind = "between",
				a = parts[4],
				b = parts[6],
			}
		else
			local coords = split(parts[3], ",")

			instrs[name] = {
				kind = "relative",
				x = coords[1],
				y = coords[2],
				from = parts[5],
			}
		end
	end

	local deps = {}
	local TARGET <const> = "SHOVEL"

	compute_deps(deps, instrs, TARGET)

	local ctx = {}

	while #deps > 0 do
		local id = table.remove(deps)
		local instr = instrs[id]
		local kind = instr.kind

		if ctx[id] == nil then
			if kind == "between" then
				local a = ctx[instr.a]
				local b = ctx[instr.b]

				ctx[id] = {
					x = (a.x + b.x) // 2,
					y = (a.y + b.y) // 2,
				}
			elseif kind == "relative" then
				local from = ctx[instr.from]

				ctx[id] = {
					x = from.x + instr.x,
					y = from.y + instr.y,
				}
			elseif kind == "at" then
				ctx[id] = {
					x = instr.x,
					y = instr.y,
				}
			else
				assert(false, "bad kind: " .. kind)
			end
		end
	end

	print(ctx[TARGET].x .. "," .. ctx[TARGET].y)
end

main()
