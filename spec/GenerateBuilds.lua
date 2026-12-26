local t_insert = table.insert

local function fetchBuilds(path, buildList)
	buildList = buildList or {}
	for file in lfs.dir(path) do
		if file ~= "." and file ~= ".." then
			local f = path..'/'..file
			local attr = lfs.attributes (f)
			assert(type(attr) == "table")
			if attr.mode == "directory" then
				fetchBuilds(f, buildList)
			else
				if file:match("^.+(%..+)$") == ".xml" then
					local fileHnd, errMsg = io.open(f, "r")
					if not fileHnd then
						return nil, errMsg
					end
					local fileText = fileHnd:read("*a")
					fileHnd:close()
					buildList[f] = fileText
				end
			end
		end
	end
	return buildList
end

-- Nested tables are left out: some hold cyclic references to items and skills
function buildTable(tableName, values)
	local string = tableName .. " = {"
	for key, value in pairsSortByKey(values) do
		if type(value) == "boolean" then
			string = string .. "[\"" .. key .. "\"] = " .. (value and "true" or "false") .. ",\n"
		elseif type(value) == "string" then
			string = string .. "[\"" .. key .. "\"] = \"" .. value .. "\",\n"
		elseif type(value) == "number" then
			string = string .. "[\"" .. key .. "\"] = " .. round(value, 4) .. ",\n"
		end
	end
	string = string .. "}\n"
	return string
end

-- These point back at whole item, gem and skill objects, not at results
local referenceKeys = { sourceItem = true, sourceGem = true, sourceSkill = true }

-- Full precision JSON with sorted keys, for checking other implementations against.
-- JSON has no infinity or NaN, so those are written as the strings "inf", "-inf" and "nan".
local function toJSON(value, indent)
	if type(value) == "table" then
		local lines = { }
		for key, child in pairsSortByKey(value, function(a, b) return tostring(a) < tostring(b) end) do
			if not referenceKeys[key] then
				t_insert(lines, indent .. "\t" .. toJSON(tostring(key)) .. ": " .. toJSON(child, indent .. "\t"))
			end
		end
		return #lines == 0 and "{}" or "{\n" .. table.concat(lines, ",\n") .. "\n" .. indent .. "}"
	elseif type(value) == "number" then
		if value ~= value then
			return '"nan"'
		elseif value == math.huge or value == -math.huge then
			return value > 0 and '"inf"' or '"-inf"'
		end
		return string.format("%.17g", value)
	elseif type(value) == "string" then
		return '"' .. value:gsub('[%c"\\]', function(c) return string.format("\\u%04x", c:byte()) end) .. '"'
	elseif type(value) == "boolean" then
		return tostring(value)
	end
	error("cannot export a " .. type(value))
end

local buildList = fetchBuilds("../spec/TestBuilds")
for filename, testBuild in pairsSortByKey(buildList) do
	loadBuildFromXML(testBuild)
	local fileHnd, errMsg = io.open(filename:gsub("^(.+)%..+$", "%1.lua"), "w+")
	fileHnd:write("return {\n   xml = [[")
	fileHnd:write(testBuild)
	fileHnd:write("]],\n    ")
	fileHnd:write(buildTable("output", build.calcsTab.mainOutput) .. "\n}")
	fileHnd:close()

	local jsonHnd = assert(io.open(filename:gsub("^(.+)%..+$", "%1.json"), "w+"))
	jsonHnd:write(toJSON({
		treeVersion = build.spec.treeVersion,
		output = build.calcsTab.mainOutput,
	}, ""), "\n")
	jsonHnd:close()
end
