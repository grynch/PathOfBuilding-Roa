-- Records what the Lua calculation knew about the player just before it worked out life and
-- defences, together with the results it got. The Rust tests start from the same modifiers and
-- must reach the same results. See README.md in this folder for how to run it.
local outDir = arg[1]
local buildPaths = { select(2, unpack(arg)) }
arg = { }
dofile("HeadlessWrapper.lua")
local calcs = require("Modules.CalcBase")

local function encodeNumber(n)
	if n ~= n or n == math.huge or n == -math.huge then
		error("cannot store a non-finite number")
	end
	return n == math.floor(n) and math.abs(n) < 2 ^ 53 and string.format("%d", n) or string.format("%.17g", n)
end

local function encodeString(s)
	return '"' .. s:gsub('[\\"]', "\\%0"):gsub("\n", "\\n") .. '"'
end

-- Fields that Lua adds to a modifier or tag for its own use. EvalMod does not read them, and the Rust
-- modifier types do not have them.
local bookkeeping = { sourceSlot = true, replaced = true, converted = true, warcryPowerBonus = true }

-- Like writeLuaTable, which keeps only 14 digits of a number and accepts live game objects.
local function encode(v, depth)
	depth = depth or 0
	if depth > 6 then
		error("value nests too deeply, so it is probably a live game object")
	end
	local t = type(v)
	if t == "number" then
		return encodeNumber(v)
	elseif t == "string" then
		return encodeString(v)
	elseif t == "boolean" then
		return tostring(v)
	elseif t ~= "table" then
		error("cannot store a " .. t)
	end
	local keys, out = { }, { }
	for k in pairs(v) do
		if not bookkeeping[k] then
			table.insert(keys, k)
		end
	end
	table.sort(keys, function(a, b)
		if type(a) == type(b) then
			return a < b
		end
		return type(a) < type(b)
	end)
	for i, k in ipairs(keys) do
		local key = type(k) == "number" and k or encodeString(k)
		out[i] = "[" .. key .. "]=" .. encode(v[k], depth + 1)
	end
	return "{" .. table.concat(out, ",") .. "}"
end

local function encodeScalars(t)
	local out = { }
	for k, v in pairs(t) do
		if type(v) == "boolean" or type(v) == "string" or (type(v) == "number" and v == v and math.abs(v) ~= math.huge) then
			out[k] = v
		end
	end
	return encode(out)
end

-- Modifiers that hold live objects (granted skills, for example) are listed by name in "omitted".
local function encodeActor(actor)
	assert(not actor.modDB.parent, "actor modifier databases are expected to have no parent")
	local names, mods, omitted, items = { }, { }, { }, { }
	for name in pairs(actor.modDB.mods) do
		table.insert(names, name)
	end
	table.sort(names)
	for _, name in ipairs(names) do
		for _, mod in ipairs(actor.modDB.mods[name]) do
			local ok, text = pcall(encode, mod)
			if ok then
				table.insert(mods, text)
			elseif omitted[#omitted] ~= name then
				table.insert(omitted, name)
			end
		end
	end
	for slot, item in pairs(actor.itemList or { }) do
		if item.armourData then
			items[slot] = { Armour = item.armourData.Armour or 0, Evasion = item.armourData.Evasion or 0 }
		end
	end
	local allOneHanded = { }
	for _, weapon in ipairs({ actor.weaponData1 or { }, actor.weaponData2 or { } }) do
		if weapon.countsAsAll1H then
			for key, value in pairs(weapon) do
				local var = type(key) == "string" and key:match("^Added(Using%a+)$")
				if var then
					allOneHanded[var] = value and true or false
				end
			end
			break
		end
	end
	return "{\nconditions=" .. encodeScalars(actor.modDB.conditions)
		.. ",\nmultipliers=" .. encodeScalars(actor.modDB.multipliers)
		.. ",\noutput=" .. encodeScalars(actor.output)
		.. ",\narmourData=" .. encode(items)
		.. ",\nallOneHanded=" .. encode(allOneHanded)
		.. ",\nomitted=" .. encode(omitted)
		.. ",\nmods={\n" .. table.concat(mods, ",\n") .. "\n}}"
end

-- Totals for every modifier name the player has, alone and for a melee attack with a slot.
-- Totals that are the same as having no modifiers are left out.
local totalCfgs = { none = false, attack = {
	flags = bit.bor(ModFlag.Attack, ModFlag.Hit, ModFlag.Melee, ModFlag.Weapon, ModFlag.Axe, ModFlag.WeaponMelee, ModFlag.Weapon2H),
	keywordFlags = bit.bor(KeywordFlag.Attack, KeywordFlag.Hit, KeywordFlag.Physical),
	slotName = "Weapon 1",
} }
local function encodeTotals(modDB)
	local totals = { }
	for cfgName, cfg in pairs(totalCfgs) do
		cfg = cfg or nil
		local out = { BASE = { }, INC = { }, MORE = { }, FLAG = { }, OVERRIDE = { } }
		for name in pairs(modDB.mods) do
			for _, modType in ipairs({ "BASE", "INC" }) do
				local sum = modDB:Sum(modType, cfg, name)
				out[modType][name] = sum ~= 0 and sum or nil
			end
			local more = modDB:More(cfg, name)
			out.MORE[name] = more ~= 1 and more or nil
			out.FLAG[name] = modDB:Flag(cfg, name) and true or nil
			local override = modDB:Override(cfg, name)
			out.OVERRIDE[name] = type(override) == "number" and override or nil
		end
		totals[cfgName] = out
	end
	return encode(totals)
end

local function encodeState(actor)
	return "{\ntotals=" .. encodeTotals(actor.modDB) .. ",\nplayer=" .. encodeActor(actor) .. ",\nenemy=" .. encodeActor(actor.enemy) .. "}"
end

-- The calculation runs many times per build. Keep the last state for each player database, then
-- use the one behind the final result.
local states
local function record(stage, actor)
	if actor.player == actor or actor == actor.enemy.enemy then
		states[actor.modDB] = states[actor.modDB] or { }
		states[actor.modDB][stage] = encodeState(actor)
	end
end

local lifeMana = doActorLifeMana
function doActorLifeMana(actor)
	if actor.enemy then
		record("life", actor)
	end
	return lifeMana(actor)
end

local defence = calcs.defence
function calcs.defence(env, actor)
	if actor == env.player then
		record("defence", actor)
	end
	return defence(env, actor)
end

local expectedKeys = { "Str", "Dex", "Int", "Life", "Mana", "ChaosInoculation", "LowLifePercentage", "FullLifePercentage", "Armour", "Gear:Armour" }
for _, elem in ipairs({ "Fire", "Cold", "Lightning", "Chaos" }) do
	for _, key in ipairs({ "%sResist", "%sResistTotal", "%sResistOverCap", "%sResistOver75", "Missing%sResist", "%sResistOverTime",
		"Totem%sResist", "Totem%sResistTotal", "Totem%sResistOverCap", "MissingTotem%sResist" }) do
		table.insert(expectedKeys, key:format(elem))
	end
end

-- Extra cases for rules that no sample build uses, added through the custom modifier box.
local extraCases = { ["Generals Perforate Zerker"] = {
	["conversions"] = [[
Converts all Evasion Rating to Armour. Dexterity provides no bonus to Evasion Rating
Gain 15% of Maximum Life as Extra Armour
80% of Maximum Mana is Converted to twice that much Armour
20% of Maximum Life Converted to Energy Shield
Armour is increased by Overcapped Fire Resistance
Modifiers to Fire Resistance also apply to Cold and Lightning Resistances at 50% of their Value
Modifiers to Maximum Fire Resistance also apply to Maximum Cold and Lightning Resistances
Elemental Resistances are capped by your highest Maximum Elemental Resistance instead
+3% to maximum Fire Resistance
+5% to maximum Cold Resistance
+90% to Fire Resistance
+35% Chaos Resistance against Damage Over Time
10% increased Fire Resistance
You count as on Low Life while at 55% of maximum Life or below]],
	["chaos inoculation"] = [[
Maximum Life becomes 1, Immune to Chaos Damage
Strength provides no bonus to Maximum Life
Gain 15% of Maximum Life as Extra Armour
Gain Ward instead of 50% of Armour and Evasion Rating from Equipped Body Armour
Armour is increased by Uncapped Fire Resistance
+1 to Armour per 5 Strength
1% increased Armour per 50 Strength
You count as on Full Life while at 90% of maximum Life or above]],
} }

local function export(name, customMods)
	if customMods then
		build.configTab.input.customMods = customMods
		build.configTab:BuildModList()
		states = { }
		build.buildFlag = true
		runCallback("OnFrame")
	end
	assert(not launch.promptMsg, launch.promptMsg)
	local player = build.calcsTab.mainEnv.player
	local state = assert(states[player.modDB], "no state recorded for the final calculation")
	local expected = { }
	for _, key in ipairs(expectedKeys) do
		expected[key] = player.output[key] or false
	end
	local file = assert(io.open(outDir .. "/" .. name .. ".lua", "w"))
	file:write("{\nexpected=", encode(expected), ",\nlife=", state.life, ",\ndefence=", state.defence, "}\n")
	file:close()
	print(name, player.output.Life, player.output.Armour, player.output.FireResist, player.output.ColdResist)
end

for _, path in ipairs(buildPaths) do
	local file = assert(io.open(path, "r"))
	local xml = file:read("*a")
	file:close()
	local name = path:match("([^/]+)%.xml$")
	states = { }
	loadBuildFromXML(xml, name)
	export(name)
	local previousMods = build.configTab.input.customMods
	for caseName, customMods in pairs(extraCases[name] or { }) do
		export(name .. " - " .. caseName, (previousMods or "") .. "\n" .. customMods)
	end
end
