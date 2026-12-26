-- Usage: luajit compare.lua <ModCache.lua> <file written by the Rust test>
-- Compares the two and exits with an error if they differ, apart from:
-- 1. Numbers that ModCache.lua holds as strings. Rust loads them as numbers.
-- 2. Tags after a gap in the tag list. Lua's `ipairs` never reaches them, and Rust drops them.
local expected = dofile(arg[1])
local differences, converted, unreachable = 0, 0, 0

local function differ(path, a, b)
	differences = differences + 1
	if differences <= 20 then
		print(("%s: Lua has %s, Rust has %s"):format(path, tostring(a), tostring(b)))
	end
end

local function compare(path, a, b)
	if type(a) == "string" and type(b) == "number" and tonumber(a) == b then
		converted = converted + 1
	elseif type(a) ~= "table" or type(b) ~= "table" then
		if a ~= b then
			differ(path, a, b)
		end
	else
		for key, value in pairs(a) do
			if b[key] == nil and type(key) == "number" and a.keywordFlags and a[key - 1] == nil and key > 1 then
				unreachable = unreachable + 1
			else
				compare(path .. "." .. tostring(key), value, b[key])
			end
		end
		for key, value in pairs(b) do
			if a[key] == nil then
				differ(path .. "." .. tostring(key), nil, value)
			end
		end
	end
end

local loaded, seen = 0, {}
for statement in io.lines(arg[2]) do
	local line, mods, extra = assert(loadstring(statement))()
	loaded = loaded + 1
	seen[line] = true
	if expected[line] then
		compare(line, expected[line], { mods, extra })
	else
		differ(line, nil, "an entry")
	end
end
local total = 0
for line in pairs(expected) do
	total = total + 1
	if not seen[line] then
		differ(line, "an entry", nil)
	end
end
print(("%d of %d entries compared, %d differences, %d strings converted to numbers, %d unreachable tags dropped")
	:format(loaded, total, differences, converted, unreachable))
os.exit(differences == 0 and loaded == total and total > 0 and 0 or 1)
