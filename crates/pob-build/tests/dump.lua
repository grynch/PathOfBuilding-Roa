-- Writes the reference files in tests/golden from the Lua Path of Building.
-- Run from src/ with LuaJIT and the lua-zlib rock (the headless Inflate and Deflate are stubs):
--   LUA_PATH="../runtime/lua/?.lua;../runtime/lua/?/init.lua;;" luajit ../crates/pob-build/tests/dump.lua
-- LuaJIT versions without "?." and "..=" can't load src/Classes/CompareBuySimilar.lua. Rewrite those lines in a
-- scratch copy.
-- The Lua loader picks at random between "Vaal Righteous Fire" and "Vaal Righteous Fire of Arcane Devotion" in the
-- Cospri's build, because both have the same skill id. Run again if the second one appears.
-- For each sample build it writes:
--   <name>.txt       what the Lua code holds after loading the XML
--   <name>.code      the share code that the Lua code generates for that build
--   <name>.code.txt  what the Lua code holds after loading that share code

dofile("HeadlessWrapper.lua")
newBuild()
local zlib = require("zlib")
function Deflate(data)
	return (zlib.deflate(9)(data, "finish"))
end
function Inflate(data)
	return (zlib.inflate()(data))
end

local outDir = "../crates/pob-build/tests/golden/"
local builds = { "Dual Savior", "Dual Wield Cospris CoC", "Generals Perforate Zerker", "Mirage Archer Toxic Rain", "OccVortex" }

-- The loader removes passives that are not connected to the class start on the tree data it uses.
-- Remember what the build says, to list them.
local savedNodes = { }
local importFromNodeList = common.classes.PassiveSpec.ImportFromNodeList
common.classes.PassiveSpec.ImportFromNodeList = function(self, className, classId, ascendClassId, secondaryAscendClassId, hashList, ...)
	savedNodes[self] = hashList
	return importFromNodeList(self, className, classId, ascendClassId, secondaryAscendClassId, hashList, ...)
end

local function sortedKeys(tbl)
	local keys = { }
	for key in pairs(tbl) do
		keys[#keys + 1] = key
	end
	table.sort(keys)
	return keys
end

local function dump()
	local out = { }
	local function add(indent, key, ...)
		local vals = { }
		for i = 1, select("#", ...) do
			vals[i] = tostring((select(i, ...)))
		end
		out[#out + 1] = string.rep("  ", indent) .. key .. ": " .. table.concat(vals, " | ")
	end

	add(0, "level", build.characterLevel)
	add(0, "bandit", build.bandit)
	add(0, "pantheon", build.pantheonMajorGod, build.pantheonMinorGod)
	add(0, "mainSocketGroup", build.mainSocketGroup)

	local skillsTab = build.skillsTab
	add(0, "activeSkillSet", skillsTab.activeSkillSetId)
	for _, setId in ipairs(skillsTab.skillSetOrderList) do
		local set = skillsTab.skillSets[setId]
		add(0, "skillSet", set.id, set.title)
		for _, group in ipairs(set.socketGroupList) do
			-- Groups with a source are granted by items, and the Lua code adds and removes them itself
			if not group.source then
				add(1, "group", group.slot, group.label, group.enabled, group.includeInFullDPS or false, group.mainActiveSkill, group.mainActiveSkillCalcs)
				for _, gem in ipairs(group.gemList) do
					add(2, "gem", gem.nameSpec, gem.gemData and gem.gemData.gameId, gem.skillId, gem.level, gem.quality, gem.enabled, gem.enableGlobal1, gem.enableGlobal2, gem.count, gem.skillPart, gem.skillMinion)
				end
			end
		end
	end

	local itemsTab = build.itemsTab
	for _, itemId in ipairs(itemsTab.itemOrderList) do
		local item = itemsTab.items[itemId]
		add(0, "item", item.id, item.rarity, item.title, item.baseName)
		local sockets = ""
		for i, socket in ipairs(item.sockets) do
			sockets = sockets .. (i == 1 and "" or socket.group == item.sockets[i - 1].group and "-" or " ") .. socket.color
		end
		add(1, "properties", item.uniqueID, item.itemLevel, item.quality, sockets, item.variant, item.corrupted or false)
		for _, listName in ipairs({ "enchant", "scourge", "implicit", "explicit", "crucible" }) do
			for _, modLine in ipairs(item[listName .. "ModLines"]) do
				if not modLine.addedFromBase then
					-- The Lua code joins some lines when its modifier parser needs both, which reading does not do
					for line in modLine.line:gmatch("[^\n]+") do
						-- Without a value range in the line, the Lua range is only a default
						add(1, listName, line, line:match("%(%-?[%d%.]+%-%-?[%d%.]+%)") and modLine.range or nil)
					end
				end
			end
		end
	end
	add(0, "activeItemSet", itemsTab.activeItemSetId)
	for _, setId in ipairs(itemsTab.itemSetOrderList) do
		local set = itemsTab.itemSets[setId]
		add(0, "itemSet", set.id, set.title, set.useSecondWeaponSet or false)
		for _, slotName in ipairs(sortedKeys(itemsTab.slots)) do
			local slot = set[slotName]
			if slot and slot.selItemId and slot.selItemId > 0 then
				add(1, "slot", slotName, slot.selItemId, slot.active or false)
			end
		end
	end

	local treeTab = build.treeTab
	add(0, "activeSpec", treeTab.activeSpec)
	for _, spec in ipairs(treeTab.specList) do
		add(0, "spec", spec.title, spec.treeVersion, spec.curClassId, spec.curAscendClassId, spec.curSecondaryAscendClassId or 0)
		add(1, "nodes", table.concat(sortedKeys(spec.allocNodes), ","))
		local dropped = { }
		for _, nodeId in ipairs(savedNodes[spec]) do
			if not spec.allocNodes[nodeId] then
				dropped[nodeId] = true
			end
		end
		add(1, "dropped", table.concat(sortedKeys(dropped), ","))
		for _, nodeId in ipairs(sortedKeys(spec.masterySelections)) do
			add(1, "mastery", nodeId, spec.masterySelections[nodeId])
		end
		for _, nodeId in ipairs(sortedKeys(spec.jewels)) do
			if spec.jewels[nodeId] > 0 then
				add(1, "jewel", nodeId, spec.jewels[nodeId])
			end
		end
	end
	return table.concat(out, "\n") .. "\n"
end

-- Take the state after loading and before the first calculation, because the calculations change it:
-- they add skills granted by items and clear gem options that don't apply.
local loaded
local calcsTabClass = common.classes.CalcsTab
local buildOutput = calcsTabClass.BuildOutput
calcsTabClass.BuildOutput = function(...)
	loaded = loaded or dump()
	return buildOutput(...)
end
local function load(xmlText, name)
	loaded = nil
	loadBuildFromXML(xmlText, name)
	return loaded
end

local function writeFile(name, text)
	local file = assert(io.open(outDir .. name, "wb"))
	file:write(text)
	file:close()
end

for _, name in ipairs(builds) do
	local file = assert(io.open("../spec/TestBuilds/3.13/" .. name .. ".xml", "rb"))
	local xmlText = file:read("*a")
	file:close()
	writeFile(name .. ".txt", load(xmlText, name))
	-- Same steps as the Generate and Import buttons in ImportTab.lua
	local code = common.base64.encode(Deflate(build:SaveDB("code"))):gsub("+", "-"):gsub("/", "_")
	writeFile(name .. ".code", code)
	writeFile(name .. ".code.txt", load(Inflate(common.base64.decode(code:gsub("-", "+"):gsub("_", "/"))), name))
end
