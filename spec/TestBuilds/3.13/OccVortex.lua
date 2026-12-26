return {
   xml = [[<?xml version="1.0" encoding="UTF-8"?>
<PathOfBuilding>
	<Build level="99" targetVersion="3_0" pantheonMajorGod="None" bandit="None" className="Witch" ascendClassName="Occultist" mainSocketGroup="5" viewMode="CALCS" pantheonMinorGod="None">
		<PlayerStat stat="AverageHit" value="73773.92"/>
		<PlayerStat stat="AverageDamage" value="73773.92"/>
		<PlayerStat stat="Speed" value="0"/>
		<PlayerStat stat="Speed" value="0"/>
		<PlayerStat stat="Speed" value="0"/>
		<PlayerStat stat="PreEffectiveCritChance" value="2.6"/>
		<PlayerStat stat="CritChance" value="2.6"/>
		<PlayerStat stat="CritMultiplier" value="1"/>
		<PlayerStat stat="HitChance" value="100"/>
		<PlayerStat stat="TotalDPS" value="0"/>
		<PlayerStat stat="TotalDot" value="566925.51596343"/>
		<PlayerStat stat="WithDotDPS" value="566925.51596343"/>
		<PlayerStat stat="WithBleedDPS" value="0"/>
		<PlayerStat stat="IgniteDPS" value="79.1945"/>
		<PlayerStat stat="IgniteDamage" value="358.26083333333"/>
		<PlayerStat stat="WithIgniteDPS" value="79.1945"/>
		<PlayerStat stat="WithPoisonDPS" value="0"/>
		<PlayerStat stat="TotalDotDPS" value="567004.71046343"/>
		<PlayerStat stat="CombinedDPS" value="567004.71046343"/>
		<PlayerStat stat="CombinedAvg" value="0"/>
		<PlayerStat stat="Cooldown" value="0.96666666666667"/>
		<PlayerStat stat="AreaOfEffectRadius" value="21"/>
		<PlayerStat stat="ManaCost" value="72"/>
		<PlayerStat stat="Str" value="207"/>
		<PlayerStat stat="ReqStr" value="155"/>
		<PlayerStat stat="Dex" value="135"/>
		<PlayerStat stat="ReqDex" value="111"/>
		<PlayerStat stat="Int" value="430"/>
		<PlayerStat stat="ReqInt" value="188"/>
		<PlayerStat stat="Devotion" value="0"/>
		<PlayerStat stat="Life" value="6728"/>
		<PlayerStat stat="Spec:LifeInc" value="201"/>
		<PlayerStat stat="LifeUnreserved" value="6728"/>
		<PlayerStat stat="LifeUnreservedPercent" value="100"/>
		<PlayerStat stat="LifeRegen" value="329.616"/>
		<PlayerStat stat="LifeLeechGainRate" value="0"/>
		<PlayerStat stat="Mana" value="1391"/>
		<PlayerStat stat="Spec:ManaInc" value="43"/>
		<PlayerStat stat="ManaUnreserved" value="140"/>
		<PlayerStat stat="ManaUnreservedPercent" value="10.064701653487"/>
		<PlayerStat stat="ManaRegen" value="89.6"/>
		<PlayerStat stat="ManaLeechGainRate" value="0"/>
		<PlayerStat stat="EnergyShield" value="1659"/>
		<PlayerStat stat="Spec:EnergyShieldInc" value="114"/>
		<PlayerStat stat="EnergyShieldRegen" value="0"/>
		<PlayerStat stat="EnergyShieldLeechGainRate" value="0"/>
		<PlayerStat stat="Evasion" value="1971"/>
		<PlayerStat stat="Spec:EvasionInc" value="25"/>
		<PlayerStat stat="MeleeEvadeChance" value="11"/>
		<PlayerStat stat="MeleeEvadeChance" value="11"/>
		<PlayerStat stat="ProjectileEvadeChance" value="11"/>
		<PlayerStat stat="Armour" value="4193"/>
		<PlayerStat stat="Spec:ArmourInc" value="20"/>
		<PlayerStat stat="PhysicalDamageReduction" value="39.418"/>
		<PlayerStat stat="EffectiveMovementSpeedMod" value="1.89"/>
		<PlayerStat stat="BlockChance" value="24"/>
		<PlayerStat stat="SpellBlockChance" value="0"/>
		<PlayerStat stat="AttackDodgeChance" value="0"/>
		<PlayerStat stat="SpellDodgeChance" value="0"/>
		<PlayerStat stat="FireResist" value="75"/>
		<PlayerStat stat="FireResistOverCap" value="23.418"/>
		<PlayerStat stat="ColdResist" value="75"/>
		<PlayerStat stat="ColdResistOverCap" value="44.418"/>
		<PlayerStat stat="LightningResist" value="75"/>
		<PlayerStat stat="LightningResistOverCap" value="25.418"/>
		<PlayerStat stat="ChaosResist" value="68"/>
		<PlayerStat stat="ChaosResistOverCap" value="0"/>
		<PlayerStat stat="PowerCharges" value="0"/>
		<PlayerStat stat="PowerChargesMax" value="3"/>
		<PlayerStat stat="FrenzyCharges" value="0"/>
		<PlayerStat stat="FrenzyChargesMax" value="3"/>
		<PlayerStat stat="EnduranceCharges" value="3"/>
		<PlayerStat stat="EnduranceChargesMax" value="3"/>
	</Build>
	<Import/>
	<Calcs>
		<Input name="misc_buffMode" string="EFFECTIVE"/>
		<Input name="skill_number" number="5"/>
		<Section collapsed="false" id="SkillSelect"/>
		<Section collapsed="false" id="HitDamage"/>
		<Section collapsed="false" id="Warcries"/>
		<Section collapsed="false" id="Dot"/>
		<Section collapsed="false" id="Speed"/>
		<Section collapsed="false" id="Crit"/>
		<Section collapsed="false" id="Impale"/>
		<Section collapsed="false" id="SkillTypeStats"/>
		<Section collapsed="false" id="HitChance"/>
		<Section collapsed="false" id="Bleed"/>
		<Section collapsed="false" id="Poison"/>
		<Section collapsed="false" id="Ignite"/>
		<Section collapsed="false" id="Decay"/>
		<Section collapsed="false" id="LeechGain"/>
		<Section collapsed="false" id="EleAilments"/>
		<Section collapsed="false" id="MiscEffects"/>
		<Section collapsed="false" id="Attributes"/>
		<Section collapsed="false" id="Life"/>
		<Section collapsed="false" id="Mana"/>
		<Section collapsed="false" id="EnergyShield"/>
		<Section collapsed="false" id="Armour"/>
		<Section collapsed="false" id="Evasion"/>
		<Section collapsed="false" id="Resist"/>
		<Section collapsed="false" id="Block"/>
		<Section collapsed="false" id="MiscDefences"/>
		<Section collapsed="false" id="DamageTaken"/>
	</Calcs>
	<Skills sortGemsByDPSField="CombinedDPS" sortGemsByDPS="true" defaultGemQuality="nil" defaultGemLevel="nil" showSupportGemTypes="ALL" showAltQualityGems="false">
		<Skill mainActiveSkillCalcs="1" enabled="true" slot="Weapon 2" mainActiveSkill="1">
			<Gem enableGlobal2="true" level="20" gemId="Metadata/Items/Gems/SkillGemFlameDash" skillId="FlameDash" enableGlobal1="true" qualityId="Default" quality="20" enabled="true" nameSpec="Flame Dash"/>
			<Gem enableGlobal2="true" level="20" gemId="Metadata/Items/Gems/SupportGemIncreasedAreaOfEffect" skillId="SupportIncreasedAreaOfEffect" enableGlobal1="true" qualityId="Default" quality="20" enabled="true" nameSpec="Increased Area of Effect"/>
			<Gem enableGlobal2="true" level="5" gemId="Metadata/Items/Gems/SkillGemClarity" skillId="Clarity" enableGlobal1="true" qualityId="Default" quality="0" enabled="true" nameSpec="Clarity"/>
		</Skill>
		<Skill mainActiveSkillCalcs="1" enabled="true" slot="Weapon 1" mainActiveSkill="1">
			<Gem enableGlobal2="true" level="20" gemId="Metadata/Items/Gems/SkillGemStormBrand" skillId="ConduitSigil" enableGlobal1="true" qualityId="Default" quality="0" enabled="true" nameSpec="Storm Brand"/>
			<Gem enableGlobal2="true" level="20" gemId="Metadata/Items/Gems/SupportGemIncreasedCriticalStrikes" skillId="SupportIncreasedCriticalStrikes" enableGlobal1="true" qualityId="Default" quality="0" enabled="true" nameSpec="Increased Critical Strikes"/>
			<Gem enableGlobal2="true" level="20" gemId="Metadata/Items/Gems/SkillGemColdSnap" skillId="ColdSnap" enableGlobal1="true" qualityId="Default" quality="0" enabled="true" nameSpec="Cold Snap"/>
		</Skill>
		<Skill mainActiveSkillCalcs="1" enabled="true" slot="Gloves" mainActiveSkill="1">
			<Gem enableGlobal2="true" level="20" gemId="Metadata/Items/Gems/SkillGemEnduringCry" skillId="EnduringCry" enableGlobal1="true" qualityId="Default" quality="20" enabled="true" nameSpec="Enduring Cry"/>
			<Gem enableGlobal2="true" level="20" gemId="Metadata/Items/Gems/SupportGemSecondWind" skillId="SupportAdditionalCooldown" enableGlobal1="true" qualityId="Default" quality="0" enabled="true" nameSpec="Second Wind"/>
			<Gem enableGlobal2="true" level="20" gemId="Metadata/Items/Gems/SkillGemFrostBomb" skillId="FrostBomb" enableGlobal1="true" qualityId="Default" quality="20" enabled="true" nameSpec="Frost Bomb"/>
			<Gem enableGlobal2="true" level="2" gemId="Metadata/Items/Gems/SupportGemArcaneSurge" skillId="SupportArcaneSurge" enableGlobal1="true" qualityId="Default" quality="20" enabled="true" nameSpec="Arcane Surge"/>
		</Skill>
		<Skill mainActiveSkillCalcs="1" enabled="true" slot="Boots" mainActiveSkill="1">
			<Gem enableGlobal2="true" level="20" gemId="Metadata/Items/Gems/SkillGemShieldCharge" skillId="NewShieldCharge" enableGlobal1="true" qualityId="Default" quality="0" enabled="true" nameSpec="Shield Charge"/>
			<Gem enableGlobal2="true" level="20" gemId="Metadata/Items/Gems/SupportGemFortify" skillId="SupportFortify" enableGlobal1="true" qualityId="Default" quality="0" enabled="true" nameSpec="Fortify"/>
			<Gem enableGlobal2="true" level="20" gemId="Metadata/Items/Gems/SupportGemFasterAttack" skillId="SupportFasterAttack" enableGlobal1="true" qualityId="Default" quality="0" enabled="true" nameSpec="Faster Attacks"/>
		</Skill>
		<Skill mainActiveSkillCalcs="1" enabled="true" slot="Body Armour" mainActiveSkill="1">
			<Gem enableGlobal2="true" level="20" gemId="Metadata/Items/Gems/SupportGemDamageAgainstChilled" skillId="SupportDamageAgainstChilled" enableGlobal1="true" qualityId="Default" quality="10" enabled="true" nameSpec="Hypothermia"/>
			<Gem enableGlobal2="true" level="20" gemId="Metadata/Items/Gems/SupportGemControlledDestruction" skillId="SupportControlledDestruction" enableGlobal1="true" qualityId="Default" quality="20" enabled="true" nameSpec="Controlled Destruction"/>
			<Gem enableGlobal2="true" level="20" gemId="Metadata/Items/Gems/SupportGemRapidDecay" skillId="SupportRapidDecay" enableGlobal1="true" qualityId="Default" quality="0" enabled="true" nameSpec="Swift Affliction"/>
			<Gem enableGlobal2="true" level="20" gemId="Metadata/Items/Gems/SupportGemEfficacy" skillId="SupportEfficacy" enableGlobal1="true" qualityId="Default" quality="20" enabled="true" nameSpec="Efficacy"/>
			<Gem enableGlobal2="true" level="21" gemId="Metadata/Items/Gems/SupportGemConcentratedEffect" skillId="SupportConcentratedEffect" enableGlobal1="true" qualityId="Default" quality="0" enabled="true" nameSpec="Concentrated Effect"/>
			<Gem enableGlobal2="true" level="21" gemId="Metadata/Items/Gems/SkillGemFrostBoltNova" skillId="FrostBoltNova" enableGlobal1="true" qualityId="Default" quality="0" enabled="true" nameSpec="Vortex"/>
		</Skill>
		<Skill mainActiveSkillCalcs="1" enabled="true" slot="Helmet" mainActiveSkill="1">
			<Gem enableGlobal2="true" level="20" gemId="Metadata/Items/Gems/SkillGemFleshAndStone" skillId="BloodSandArmour" enableGlobal1="true" qualityId="Default" quality="0" enabled="true" nameSpec="Flesh and Stone"/>
			<Gem enableGlobal2="true" level="3" gemId="Metadata/Items/Gems/SupportGemAdditionalXP" skillId="SupportAdditionalXP" enableGlobal1="true" qualityId="Default" quality="20" enabled="true" nameSpec="Enlighten"/>
			<Gem enableGlobal2="true" level="20" gemId="Metadata/Items/Gems/SkillGemTemporalChains" skillId="TemporalChains" enableGlobal1="true" qualityId="Default" quality="0" enabled="true" nameSpec="Temporal Chains"/>
			<Gem enableGlobal2="true" level="20" gemId="Metadata/Items/Gems/SkillGemEnfeeble" skillId="Enfeeble" enableGlobal1="true" qualityId="Default" quality="0" enabled="true" nameSpec="Enfeeble"/>
		</Skill>
	</Skills>
	<Tree activeSpec="1">
		<Spec ascendClassId="1" nodes="7388,4184,40644,2292,46896,44955,48362,61308,32345,30338,49254,39085,15073,36774,8948,47251,61320,21575,61419,41263,4973,8001,1203,15711,21835,35894,58198,46408,18769,37127,17018,55247,38190,5129,48778,17821,32710,38900,6712,33435,1031,41989,3452,47630,4397,13009,11162,25058,15365,21170,24050,21075,42583,19939,18378,33296,60398,37671,17579,42686,8833,27203,41472,13714,61653,27659,1767,46910,19501,11420,12536,33479,61471,54694,53732,31875,22088,9864,19635,18865,26866,36858,36412,1822,36634,42760,38805,53456,21958,33755,62021,36226,44799,15064,43242,10490,56186,3656,4367,14936,22090,44184,65167,5972,65034,4502,63976,36949,63799,27096,27929,31984,57264,38995,21330,53279,54447,55332,21934,39648,21460,17735,40705,10031,22473,32417,51212,16775,40609,9877,31344,55485" treeVersion="3_13" classId="3">
			<EditedNodes/>
			<URL>
				https://www.pathofexile.com/passive-skill-tree/AAAABAMBABzcEFiexAj0tzCvm7zq73x-WXaCwGaYrTrhj6Yi9LiT74hUR-_roS8TbR9BBLM9X1VLjDbjVrVISVGRB0J618-VLhQJvopFnX_Gl_QaOIKbBAekBQ18ug4RLTLRK5ph4jwFUrJd8lJTpldN44IQ6-6TJ0Srpr4igWpDogA1kvDVbAsG57c-TC0snDD4gsfwH9Wm0eR8g1ZIJohMs0mxaPKP-o48Bx6PGqcIl5XQ0FXGg9vyRY2Crv862KjqKPrbeg5IEQ86WFZKrJj-jxdU_goRlvnokFX5N2nYbRl88N-wmFNTUtAf2CRVrprgU9RFR58BJy9XyX6hyAxBh56hJpV6cNi9
			</URL>
			<Sockets>
				<Socket nodeId="16218" itemId="0"/>
				<Socket nodeId="11150" itemId="0"/>
				<Socket nodeId="61834" itemId="0"/>
				<Socket nodeId="64583" itemId="0"/>
				<Socket nodeId="22994" itemId="0"/>
				<Socket nodeId="48679" itemId="0"/>
				<Socket nodeId="2311" itemId="0"/>
				<Socket nodeId="9408" itemId="0"/>
				<Socket nodeId="36634" itemId="17"/>
				<Socket nodeId="29712" itemId="0"/>
				<Socket nodeId="21984" itemId="0"/>
				<Socket nodeId="26725" itemId="0"/>
				<Socket nodeId="33753" itemId="0"/>
				<Socket nodeId="31683" itemId="0"/>
				<Socket nodeId="32763" itemId="0"/>
				<Socket nodeId="55190" itemId="0"/>
				<Socket nodeId="9797" itemId="0"/>
				<Socket nodeId="12613" itemId="0"/>
				<Socket nodeId="44169" itemId="0"/>
				<Socket nodeId="41876" itemId="0"/>
				<Socket nodeId="46519" itemId="0"/>
				<Socket nodeId="33631" itemId="0"/>
				<Socket nodeId="40400" itemId="0"/>
				<Socket nodeId="3109" itemId="0"/>
				<Socket nodeId="60735" itemId="0"/>
				<Socket nodeId="46393" itemId="0"/>
				<Socket nodeId="23756" itemId="0"/>
				<Socket nodeId="59585" itemId="0"/>
				<Socket nodeId="14993" itemId="0"/>
				<Socket nodeId="6230" itemId="0"/>
				<Socket nodeId="28475" itemId="0"/>
				<Socket nodeId="61288" itemId="0"/>
				<Socket nodeId="26196" itemId="0"/>
				<Socket nodeId="61666" itemId="0"/>
				<Socket nodeId="49080" itemId="0"/>
				<Socket nodeId="54127" itemId="0"/>
				<Socket nodeId="33989" itemId="0"/>
				<Socket nodeId="34483" itemId="0"/>
				<Socket nodeId="17219" itemId="0"/>
				<Socket nodeId="46882" itemId="0"/>
				<Socket nodeId="10532" itemId="0"/>
				<Socket nodeId="61419" itemId="18"/>
				<Socket nodeId="22748" itemId="0"/>
				<Socket nodeId="51198" itemId="0"/>
				<Socket nodeId="41263" itemId="19"/>
				<Socket nodeId="24970" itemId="0"/>
				<Socket nodeId="23984" itemId="0"/>
				<Socket nodeId="49684" itemId="0"/>
				<Socket nodeId="48768" itemId="0"/>
				<Socket nodeId="12161" itemId="0"/>
				<Socket nodeId="2491" itemId="0"/>
				<Socket nodeId="13170" itemId="0"/>
				<Socket nodeId="7960" itemId="0"/>
				<Socket nodeId="18436" itemId="0"/>
				<Socket nodeId="36931" itemId="0"/>
				<Socket nodeId="6910" itemId="0"/>
				<Socket nodeId="61305" itemId="0"/>
			</Sockets>
		</Spec>
	</Tree>
	<Notes>

	</Notes>
	<TreeView searchStr="" zoomY="106" showHeatMap="false" zoomLevel="3" showStatDifferences="true" zoomX="-73"/>
	<Items activeItemSet="1" useSecondWeaponSet="false">
		<Item id="1">
			Rarity: RARE
Loath Sanctuary
Vaal Spirit Shield
Unique ID: fc24691eb70b5a54708e71b8142ebbbc86143ec938445222927b525295777c27
Item Level: 83
Quality: 0
Sockets: B-B-B
LevelReq: 70
Implicits: 1
9% increased Spell Damage
+54 to Intelligence
30% increased Energy Shield
+87 to maximum Life
+1 to Level of all Cold Spell Skill Gems
+11% to all Elemental Resistances
+43% to Cold Resistance
Corrupted
		</Item>
		<Item id="2">
			Rarity: RARE
Apocalypse Noose
Citrine Amulet
Unique ID: f6eb3e5726a37508693267904e020215c25f9267e1fe4df45f2455e2220808c9
Item Level: 83
LevelReq: 59
Implicits: 2
{crafted}Allocates Prodigal Perfection
+16 to Strength and Dexterity
+43 to Strength
+44 to maximum Energy Shield
+9% to all Elemental Resistances
+11% to Fire Resistance
{crafted}+46 to maximum Life
		</Item>
		<Item id="3">
			Rarity: RARE
Maelstrom Cry
Imbued Wand
Unique ID: ced098a69068af80586640953702e39c51e8ab027e80b7b3a9097b446b93cc06
Item Level: 71
Quality: 0
Sockets: B-B-B
LevelReq: 70
Implicits: 1
37% increased Spell Damage
+9% to Damage over Time Multiplier
Adds 8 to 12 Fire Damage to Spells
5% increased Cast Speed
+1 to Level of all Cold Spell Skill Gems
+6 Life gained on Kill
{crafted}+19% to Cold Damage over Time Multiplier
		</Item>
		<Item id="4">
			Rarity: RARE
Kraken Snare
Studded Belt
Unique ID: 2165cbcab4ec4a110e9cbec3c6d71e96767fdc39acf5849465e0623b95fb4032
Item Level: 75
LevelReq: 64
Implicits: 1
23% increased Stun Duration on Enemies
+317 to Armour
+46 to maximum Energy Shield
+92 to maximum Life
+29% to Chaos Resistance
{crafted}+14% to Lightning and Chaos Resistances
		</Item>
		<Item id="5">
			Rarity: RARE
Hate Band
Paua Ring
Unique ID: 46e05e600e119a447a18a720e9e49cf1132316c9125b7ad434971194b11d7182
Item Level: 72
LevelReq: 64
Implicits: 1
+29 to maximum Mana
+14 to all Attributes
+68 to Evasion Rating
+31 to maximum Energy Shield
+78 to maximum Life
+41% to Lightning Resistance
{crafted}+13% to Fire and Chaos Resistances
		</Item>
		<Item id="6">
			Rarity: RARE
Gloom Hold
Coral Ring
Unique ID: efc86ac7b5df717bfdbaea47dd45f77c40526efae46a3900b62c776bb4d6e160
Item Level: 63
LevelReq: 64
Implicits: 1
+30 to maximum Life
+7 to maximum Energy Shield
+78 to maximum Life
Regenerate 13.4 Life per second
+23 to maximum Mana
+23% to Cold Resistance
{crafted}+15% to Fire and Chaos Resistances
		</Item>
		<Item id="7">
			Rarity: RARE
Woe Caress
Fingerless Silk Gloves
Unique ID: 281a01ce242357b1e05cc57bfbee1cbb543a49f582b2aa4b4b432efcb4506270
Item Level: 78
Quality: 0
Sockets: R-G-B-B
LevelReq: 70
Implicits: 1
16% increased Spell Damage
Adds 1 to 23 Lightning Damage to Attacks
+92 to maximum Life
+24% to Fire Resistance
+2 Life gained for each Enemy hit by your Attacks
{crafted}+15% to Fire and Chaos Resistances
		</Item>
		<Item id="9">
			Rarity: RARE
Invasion Road
Hydrascale Boots
Unique ID: 7fca9e5aeb030c8de363c489795235118fa08ffd60e0b0805509be8864893d09
Item Level: 80
Quality: 20
Sockets: G-R-R-G
LevelReq: 70
Implicits: 0
+11 to Dexterity
47% increased Armour and Evasion
+88 to maximum Life
+27% to Chaos Resistance
30% increased Movement Speed
{crafted}+15% to Fire and Chaos Resistances
		</Item>
		<Item id="10">
			Rarity: RARE
Gale Ward
Quilted Jacket
Unique ID: dafc394c025c87f7df806c8c92c938c8125b923c3db138e39f82e8503e932a50
Item Level: 61
Quality: 20
Sockets: G-B-G-B-B-B
LevelReq: 72
Implicits: 0
32% reduced Attribute Requirements
+124 to maximum Life
+58 to maximum Mana
+33% to Cold Resistance
+40% to Lightning Resistance
Reflects 10 Physical Damage to Melee Attackers
		</Item>
		<Item id="11">
			Rarity: UNIQUE
Heretic&apos;s Veil
Deicide Mask
Unique ID: 9441019ae9c688a0c2be333c1c14d036ee380552ff7b1aa9302da663729aa481
Item Level: 70
Quality: 20
Sockets: R-B-G-B
LevelReq: 67
Implicits: 1
{crafted}24% increased Earthquake Area of Effect
+1 to Level of Socketed Curse Gems
Socketed Gems are Supported by Level 22 Blasphemy
Socketed Curse Gems have 12% reduced Mana Reservation
110% increased Evasion and Energy Shield
+44 to maximum Energy Shield
		</Item>
		<Item id="12">
			Rarity: MAGIC
Perpetual Quicksilver Flask of Staunching
Unique ID: eaed046cc0971c1090c2146e62ef5b9443b8cbab6b7adceaf0a5e6d5dea722c7
Item Level: 3
Quality: 0
LevelReq: 6
Implicits: 0
31% increased Charge Recovery
Immunity to Bleeding during Flask effect
Removes Bleeding on use
		</Item>
		<Item id="13">
			Rarity: MAGIC
Chemist&apos;s Granite Flask of Heat
Unique ID: 9267e88908433221dd05de9fcc775d17d157db91cd8333aa36bca2cd2d7bdaa5
Item Level: 54
Quality: 20
LevelReq: 27
Implicits: 0
21% reduced Charges used
Immunity to Freeze and Chill during Flask effect
Removes Freeze and Chill on use
		</Item>
		<Item id="14">
			Rarity: MAGIC
Perpetual Silver Flask of Curing
Unique ID: d5deeb09581ef0ce0d16f4a50014148dde90a9290c5de94d113bfcb3133f7293
Item Level: 31
Quality: 0
LevelReq: 22
Implicits: 0
25% increased Charge Recovery
Immune to Poison during Flask Effect
Removes Poison on use
		</Item>
		<Item id="15">
			Rarity: MAGIC
Bubbling Eternal Life Flask of Acceleration
Unique ID: 2d887378e1162109008ca16d742df9828074f9901adfd8ccd69503c1aa36d391
Item Level: 65
Quality: 0
LevelReq: 65
Implicits: 0
50% reduced Amount Recovered
135% increased Recovery rate
50% of Recovery applied Instantly
11% increased Attack Speed during Flask effect
		</Item>
		<Item id="16">
			Rarity: MAGIC
Enduring Divine Mana Flask of Warding
Unique ID: 02765758e562eb2fad64ec7f02e23d8a2d911bed4a7c72d38e17ec0cc8b20253
Item Level: 73
Quality: 20
LevelReq: 60
Implicits: 0
30% reduced Amount Recovered
Immune to Curses during Flask effect
Removes Curses on use
30% reduced Duration
Flask Effect is not removed at Full Mana
Flask Effect does not Queue
		</Item>
		<Item id="17">
			Rarity: RARE
Cataclysm Stone
Cobalt Jewel
Unique ID: 949f96690b56595beceb512b5d9977d4fffd742690bc631defc0187caa6d8640
Item Level: 72
Implicits: 0
+4% to Cold Damage over Time Multiplier
7% increased maximum Life
3% reduced Mana Cost of Skills
		</Item>
		<Item id="18">
			Rarity: RARE
Pandemonium Joy
Viridian Jewel
Unique ID: 8ff6536191b464f5299f5cb13f9dd5c072df47205015bd9970562bfbd2a6ec00
Item Level: 71
Implicits: 1
1% of Damage taken Recouped as Mana
+3% to Cold Damage over Time Multiplier
6% increased maximum Life
13% increased Mana Regeneration Rate
+10% to all Elemental Resistances
		</Item>
		<Item id="19">
			Rarity: RARE
Honour Vessel
Cobalt Jewel
Unique ID: effce7692e503b9cb919ee1cc722ce729e5a4ef09b6c309c8722b736f9cc7b1a
Item Level: 68
Implicits: 0
+4% to Cold Damage over Time Multiplier
5% increased Cast Speed with Lightning Skills
5% increased maximum Life
		</Item>
		<Slot name="Weapon 1" itemId="3"/>
		<Slot active="true" name="Flask 3" itemId="14"/>
		<Slot name="Gloves" itemId="7"/>
		<Slot name="Belt" itemId="4"/>
		<Slot active="true" name="Flask 5" itemId="16"/>
		<Slot name="Helmet" itemId="11"/>
		<Slot active="true" name="Flask 1" itemId="15"/>
		<Slot active="true" name="Flask 4" itemId="12"/>
		<Slot active="true" name="Flask 2" itemId="13"/>
		<Slot name="Weapon 2" itemId="1"/>
		<Slot name="Ring 2" itemId="6"/>
		<Slot name="Body Armour" itemId="10"/>
		<Slot name="Ring 1" itemId="5"/>
		<Slot name="Boots" itemId="9"/>
		<Slot name="Amulet" itemId="2"/>
		<ItemSet useSecondWeaponSet="false" id="1">
			<Slot name="Weapon 1Swap Abyssal Socket 5" itemId="0"/>
			<Slot name="Weapon 1 Abyssal Socket 2" itemId="0"/>
			<Slot name="Weapon 1" itemId="3"/>
			<Slot name="Boots Abyssal Socket 5" itemId="0"/>
			<Slot name="Weapon 1Swap Abyssal Socket 2" itemId="0"/>
			<Slot name="Belt Abyssal Socket 2" itemId="0"/>
			<Slot active="true" name="Flask 3" itemId="14"/>
			<Slot name="Weapon 2Swap Abyssal Socket 3" itemId="0"/>
			<Slot name="Weapon 1 Abyssal Socket 5" itemId="0"/>
			<Slot name="Weapon 2 Abyssal Socket 5" itemId="0"/>
			<Slot name="Weapon 2 Abyssal Socket 4" itemId="0"/>
			<Slot name="Weapon 1 Abyssal Socket 6" itemId="0"/>
			<Slot name="Weapon 2 Abyssal Socket 6" itemId="0"/>
			<Slot name="Weapon 2Swap Abyssal Socket 1" itemId="0"/>
			<Slot name="Boots Abyssal Socket 3" itemId="0"/>
			<Slot name="Helmet Abyssal Socket 1" itemId="0"/>
			<Slot name="Belt Abyssal Socket 6" itemId="0"/>
			<Slot name="Helmet Abyssal Socket 2" itemId="0"/>
			<Slot name="Gloves" itemId="7"/>
			<Slot name="Helmet Abyssal Socket 3" itemId="0"/>
			<Slot name="Weapon 1Swap Abyssal Socket 1" itemId="0"/>
			<Slot name="Helmet Abyssal Socket 4" itemId="0"/>
			<Slot name="Weapon 2 Abyssal Socket 1" itemId="0"/>
			<Slot name="Weapon 1 Abyssal Socket 4" itemId="0"/>
			<Slot name="Belt" itemId="4"/>
			<Slot name="Gloves Abyssal Socket 4" itemId="0"/>
			<Slot name="Boots Abyssal Socket 4" itemId="0"/>
			<Slot name="Weapon 2 Abyssal Socket 2" itemId="0"/>
			<Slot active="true" name="Flask 5" itemId="16"/>
			<Slot name="Boots Abyssal Socket 2" itemId="0"/>
			<Slot name="Belt Abyssal Socket 3" itemId="0"/>
			<Slot name="Body Armour Abyssal Socket 1" itemId="0"/>
			<Slot name="Gloves Abyssal Socket 1" itemId="0"/>
			<Slot name="Helmet Abyssal Socket 5" itemId="0"/>
			<Slot name="Helmet Abyssal Socket 6" itemId="0"/>
			<Slot name="Helmet" itemId="11"/>
			<Slot active="true" name="Flask 1" itemId="15"/>
			<Slot name="Gloves Abyssal Socket 5" itemId="0"/>
			<Slot name="Body Armour Abyssal Socket 2" itemId="0"/>
			<Slot name="Boots Abyssal Socket 6" itemId="0"/>
			<Slot name="Weapon 1 Abyssal Socket 3" itemId="0"/>
			<Slot name="Weapon 2 Abyssal Socket 3" itemId="0"/>
			<Slot name="Belt Abyssal Socket 4" itemId="0"/>
			<Slot name="Weapon 2Swap Abyssal Socket 2" itemId="0"/>
			<Slot name="Belt Abyssal Socket 1" itemId="0"/>
			<Slot name="Body Armour Abyssal Socket 3" itemId="0"/>
			<Slot active="true" name="Flask 4" itemId="12"/>
			<Slot active="true" name="Flask 2" itemId="13"/>
			<Slot name="Belt Abyssal Socket 5" itemId="0"/>
			<Slot name="Weapon 1Swap Abyssal Socket 3" itemId="0"/>
			<Slot name="Weapon 2" itemId="1"/>
			<Slot name="Weapon 2Swap Abyssal Socket 6" itemId="0"/>
			<Slot name="Boots Abyssal Socket 1" itemId="0"/>
			<Slot name="Body Armour Abyssal Socket 4" itemId="0"/>
			<Slot name="Weapon 2Swap Abyssal Socket 4" itemId="0"/>
			<Slot name="Weapon 2 Swap" itemId="0"/>
			<Slot name="Weapon 1 Swap" itemId="0"/>
			<Slot name="Weapon 1Swap Abyssal Socket 6" itemId="0"/>
			<Slot name="Ring 2" itemId="6"/>
			<Slot name="Gloves Abyssal Socket 2" itemId="0"/>
			<Slot name="Body Armour Abyssal Socket 6" itemId="0"/>
			<Slot name="Weapon 1 Abyssal Socket 1" itemId="0"/>
			<Slot name="Body Armour" itemId="10"/>
			<Slot name="Gloves Abyssal Socket 3" itemId="0"/>
			<Slot name="Ring 1" itemId="5"/>
			<Slot name="Weapon 1Swap Abyssal Socket 4" itemId="0"/>
			<Slot name="Body Armour Abyssal Socket 5" itemId="0"/>
			<Slot name="Gloves Abyssal Socket 6" itemId="0"/>
			<Slot name="Boots" itemId="9"/>
			<Slot name="Weapon 2Swap Abyssal Socket 5" itemId="0"/>
			<Slot name="Amulet" itemId="2"/>
		</ItemSet>
	</Items>
	<Config>
		<Input name="conditionCritRecently" boolean="true"/>
		<Input name="conditionEnemyChilled" boolean="true"/>
		<Input name="buffFortification" boolean="true"/>
		<Input name="useEnduranceCharges" boolean="true"/>
		<Input name="EEIgnoreHitDamage" boolean="true"/>
		<Input name="brandAttachedToEnemy" boolean="true"/>
		<Input name="conditionEnemyIgnited" boolean="true"/>
		<Input name="enemyConditionHitByLightningDamage" boolean="true"/>
		<Input name="conditionEnemyBleeding" boolean="true"/>
		<Input name="enemyIsBoss" string="Shaper"/>
	</Config>
</PathOfBuilding>]],
    output = {["AbsorptionCharges"] = 0,
["AbsorptionChargesMax"] = 0,
["AbsorptionChargesMin"] = 0,
["Accuracy"] = 466,
["AccuracyHitChance"] = 100,
["ActionSpeedMod"] = 1,
["ActiveMineLimit"] = 15,
["ActiveTrapLimit"] = 15,
["AfflictionCharges"] = 0,
["AfflictionChargesMax"] = 0,
["AfflictionChargesMin"] = 0,
["AilmentWarcryEffect"] = 1,
["AnyAegis"] = false,
["AnyBypass"] = false,
["AnyGuard"] = false,
["AnySpecificMindOverMatter"] = false,
["AnyTakenReflect"] = false,
["AreaOfEffectMod"] = 1.15,
["AreaOfEffectModSecondary"] = 1.15,
["AreaOfEffectRadius"] = 25,
["AreaOfEffectRadiusMetres"] = 2.5,
["AreaOfEffectRadiusSecondary"] = 25,
["AreaOfEffectRadiusSecondaryMetres"] = 2.5,
["Armour"] = 2438,
["ArmourDefense"] = 0,
["ArmourOnBoots"] = 215,
["AttackDodgeChance"] = 0,
["AttackDodgeChanceOverCap"] = 0,
["AttackTakenHitMult"] = 0.8,
["AverageBurstDamage"] = 79335.179,
["AverageBurstHits"] = 1,
["AverageDamage"] = 79335.179,
["AverageEvadeChance"] = 6.5,
["AverageHit"] = 79335.179,
["AverageNotHitChance"] = 6.5,
["AvoidAllDamageFromHitsChance"] = 0,
["AvoidChaosDamageChance"] = 0,
["AvoidColdDamageChance"] = 0,
["AvoidFireDamageChance"] = 0,
["AvoidLightningDamageChance"] = 0,
["AvoidPhysicalDamageChance"] = 0,
["AvoidProjectilesChance"] = 0,
["BaseChaosDamageReduction"] = 0,
["BaseChaosDamageReductionWhenHit"] = 0,
["BaseColdDamageReduction"] = 12,
["BaseColdDamageReductionWhenHit"] = 12,
["BaseFireDamageReduction"] = 12,
["BaseFireDamageReductionWhenHit"] = 12,
["BaseLightningDamageReduction"] = 12,
["BaseLightningDamageReductionWhenHit"] = 12,
["BasePhysicalDamageReduction"] = 12,
["BasePhysicalDamageReductionWhenHit"] = 12,
["BleedAvoidChance"] = 100,
["BleedChanceOnCrit"] = 0,
["BleedChanceOnHit"] = 0,
["BlindAvoidChance"] = 0,
["BlitzCharges"] = 0,
["BlitzChargesMax"] = 0,
["BlockChance"] = 24,
["BlockChanceMax"] = 75,
["BlockChanceOverCap"] = 0,
["BlockDuration"] = 0.363,
["BlockEffect"] = 100,
["BloodCharges"] = 5,
["BloodChargesMax"] = 5,
["BonusCritDotMultiplier"] = 0,
["BrineCharges"] = 0,
["BrineChargesMax"] = 3,
["BrittleAvoidChance"] = 10,
["BrittleChanceOnCrit"] = 0,
["BrittleChanceOnHit"] = 0,
["BrutalCharges"] = 0,
["BrutalChargesMax"] = 0,
["BrutalChargesMin"] = 0,
["CastRate"] = 2.6667,
["ChallengerCharges"] = 0,
["ChallengerChargesMax"] = 0,
["ChaosAegis"] = 0,
["ChaosAfterReductionTakenHitMulti"] = 0.8,
["ChaosAttackTakenHitMult"] = 0.8,
["ChaosBaseTakenHitMult"] = 0.256,
["ChaosCritAverage"] = 0,
["ChaosDamageReduction"] = 0,
["ChaosDotEHP"] = 21025,
["ChaosEffectiveAppliedArmour"] = 0,
["ChaosEnemyDamage"] = 603.2881,
["ChaosEnemyDamageMult"] = 0.664,
["ChaosEnemyOverwhelm"] = 0,
["ChaosEnemyPen"] = 0,
["ChaosEnergyShieldBypass"] = 100,
["ChaosEnergyShieldRecoup"] = 0,
["ChaosGuardAbsorbRate"] = 0,
["ChaosHitAverage"] = 0,
["ChaosLifeRecoup"] = 0,
["ChaosManaEffectiveLife"] = 6728,
["ChaosManaRecoup"] = 0,
["ChaosMaxBase"] = 0,
["ChaosMaximumHitTaken"] = 39580,
["ChaosMinBase"] = 0,
["ChaosMindOverMatter"] = 0,
["ChaosMoMHitPool"] = 6728,
["ChaosPoisonChance"] = 0,
["ChaosRecoupableDamageTaken"] = 816,
["ChaosResist"] = 68,
["ChaosResistOver75"] = 0,
["ChaosResistOverCap"] = 0,
["ChaosResistOverTime"] = 68,
["ChaosResistTakenHitMulti"] = 0.32,
["ChaosResistTotal"] = 68,
["ChaosSpellTakenHitMult"] = 0.8,
["ChaosTakenDamage"] = 603.2881,
["ChaosTakenDotMult"] = 0.32,
["ChaosTakenHit"] = 154.4418,
["ChaosTakenHitMult"] = 0.256,
["ChaosTakenReflect"] = 0.8,
["ChaosTotalHitPool"] = 6728,
["ChaosTotalPool"] = 6728,
["ChaostakenFlat"] = 0,
["ChillAvoidChance"] = 100,
["ChillChance"] = 100,
["ChillChanceOnCrit"] = 100,
["ChillChanceOnHit"] = 100,
["ChillDuration"] = 3.6364,
["ChillDurationMod"] = 1.4,
["ChillEffectMod"] = 1.8,
["ChillSourceEffect"] = 18,
["ColdAegis"] = 0,
["ColdAegisDisplay"] = 0,
["ColdAfterReductionTakenHitMulti"] = 0.8,
["ColdAttackTakenHitMult"] = 0.8,
["ColdBaseTakenHitMult"] = 0.1971,
["ColdCritAverage"] = 78913.329,
["ColdDamageReduction"] = 12,
["ColdDot"] = 763259.9023,
["ColdDotEHP"] = 37904.5455,
["ColdDotEffMult"] = 1.485,
["ColdEffectiveAppliedArmour"] = 0,
["ColdEnemyDamage"] = 1508.8935,
["ColdEnemyDamageMult"] = 0.664,
["ColdEnemyOverwhelm"] = 0,
["ColdEnemyPen"] = 3,
["ColdEnergyShieldBypass"] = 0,
["ColdEnergyShieldRecoup"] = 0,
["ColdGuardAbsorbRate"] = 0,
["ColdHitAverage"] = 78913.329,
["ColdLifeRecoup"] = 0,
["ColdManaEffectiveLife"] = 6728,
["ColdManaRecoup"] = 0,
["ColdMaxBase"] = 2064,
["ColdMaximumHitTaken"] = 63711,
["ColdMinBase"] = 1376,
["ColdMindOverMatter"] = 0,
["ColdMoMHitPool"] = 6728,
["ColdRecoupableDamageTaken"] = 1572,
["ColdResist"] = 75,
["ColdResistOver75"] = 0,
["ColdResistOverCap"] = 30,
["ColdResistOverTime"] = 75,
["ColdResistTakenHitMulti"] = 0.28,
["ColdResistTotal"] = 105,
["ColdSpellTakenHitMult"] = 0.8,
["ColdTakenDamage"] = 1508.8935,
["ColdTakenDotMult"] = 0.22,
["ColdTakenHit"] = 297.4331,
["ColdTakenHitMult"] = 0.1971,
["ColdTakenReflect"] = 0.8,
["ColdTotalHitPool"] = 8339,
["ColdTotalPool"] = 8339,
["ColdtakenFlat"] = 0,
["CombinedAvg"] = 211560.4773,
["CombinedDPS"] = 975099.7464,
["ConfiguredDamageChance"] = 88,
["ConfiguredEvadeChance"] = 6.5,
["ConfiguredNotHitChance"] = 6.5,
["CrabBarriers"] = 0,
["CrabBarriersMax"] = 0,
["CritChance"] = 2.1,
["CritDamageRolls"] = 0,
["CritEffect"] = 1,
["CritExtraDamageReduction"] = 0,
["CritIgniteDotMulti"] = 1.19,
["CritMultiplier"] = 1,
["CullMultiplier"] = 1,
["CullPercent"] = 0,
["CullingDPS"] = 0,
["CurrentBrittle"] = 0,
["CurrentChill"] = 19,
["CurrentSap"] = 0,
["CurrentScorch"] = 0,
["CurrentShock"] = 0,
["CurseAvoidChance"] = 100,
["CurseEffectOnSelf"] = 100,
["DamageReductionMax"] = 90,
["DamageRolls"] = 0,
["DamageTakenOnBlock"] = 0,
["DebuffExpirationModifier"] = 100,
["DebuffExpirationRate"] = 0,
["Devotion"] = 0,
["Dex"] = 135,
["DoubleDamageChance"] = 0,
["DoubleDamageChanceOnCrit"] = 0,
["DoubleDamageEffect"] = 0,
["Duration"] = 3.036,
["DurationMod"] = 1.005,
["EHPSurvivalTime"] = 6.0886,
["ESCost"] = 0,
["ESHasCost"] = false,
["ESPerSecondCost"] = 0,
["ESPerSecondHasCost"] = false,
["ESPercentPerSecondCost"] = 0,
["ESPercentPerSecondHasCost"] = false,
["EffectiveAttackDodgeChance"] = 0,
["EffectiveAverageBlockChance"] = 12,
["EffectiveBlockChance"] = 24,
["EffectiveMovementSpeedMod"] = 1.89,
["EffectiveProjectileBlockChance"] = 24,
["EffectiveSpellBlockChance"] = 0,
["EffectiveSpellDodgeChance"] = 0,
["EffectiveSpellProjectileBlockChance"] = 0,
["EffectiveSpellSuppressionChance"] = 0,
["EnduranceCharges"] = 3,
["EnduranceChargesDuration"] = 10,
["EnduranceChargesMax"] = 3,
["EnduranceChargesMin"] = 0,
["EnemyCritChance"] = 4.675,
["EnemyCritEffect"] = 1.014,
["EnemyCurseLimit"] = 2,
["EnemyEnergyShieldRegen"] = 0,
["EnemyLifeRegen"] = -175,
["EnemyManaRegen"] = 0,
["EnemyStunDuration"] = 0.4305,
["EnemyStunThresholdMod"] = 1,
["EnergyShield"] = 1611,
["EnergyShieldDegen"] = 0,
["EnergyShieldLeech"] = 157.8267,
["EnergyShieldLeechDuration"] = 4.8984,
["EnergyShieldLeechGainRate"] = 161.1,
["EnergyShieldLeechInstanceRate"] = 32.22,
["EnergyShieldLeechInstances"] = 13.0624,
["EnergyShieldLeechInstant"] = 0,
["EnergyShieldLeechInstantProportion"] = 0,
["EnergyShieldLeechInstantRate"] = 0,
["EnergyShieldLeechPerHit"] = 157.8267,
["EnergyShieldLeechRate"] = 161.1,
["EnergyShieldOnBlock"] = 0,
["EnergyShieldOnBody Armour"] = 62,
["EnergyShieldOnGloves"] = 52,
["EnergyShieldOnHelmet"] = 247,
["EnergyShieldOnHit"] = 0,
["EnergyShieldOnHitRate"] = 0,
["EnergyShieldOnKill"] = 0,
["EnergyShieldOnSpellBlock"] = 0,
["EnergyShieldOnSuppress"] = 0,
["EnergyShieldOnWeapon 2"] = 83,
["EnergyShieldRecharge"] = 591,
["EnergyShieldRechargeAppliesToEnergyShield"] = true,
["EnergyShieldRechargeDelay"] = 2,
["EnergyShieldRecoup"] = 0,
["EnergyShieldRecoupRecoveryAvg"] = 0,
["EnergyShieldRecoupRecoveryMax"] = 0,
["EnergyShieldRecovery"] = 0,
["EnergyShieldRecoveryCap"] = 1611,
["EnergyShieldRecoveryRateMod"] = 1,
["EnergyShieldRegen"] = 0,
["EnergyShieldRegenInc"] = 0,
["EnergyShieldRegenPercent"] = 0,
["EnergyShieldRegenRecovery"] = 0,
["EvadeChance"] = 13,
["Evasion"] = 1745,
["EvasionOnBody Armour"] = 298,
["EvasionOnBoots"] = 215,
["EvasionOnHelmet"] = 552,
["ExertedAttackUptimeRatio"] = 0,
["ExposureEffectOnSelf"] = 100,
["ExtraPoints"] = 1,
["FireAegis"] = 0,
["FireAegisDisplay"] = 0,
["FireAfterReductionTakenHitMulti"] = 0.8,
["FireAttackTakenHitMult"] = 0.8,
["FireBaseTakenHitMult"] = 0.1971,
["FireCritAverage"] = 421.85,
["FireDamageReduction"] = 12,
["FireDotEHP"] = 37904.5455,
["FireEffectiveAppliedArmour"] = 0,
["FireEnemyDamage"] = 1508.8935,
["FireEnemyDamageMult"] = 0.664,
["FireEnemyOverwhelm"] = 0,
["FireEnemyPen"] = 3,
["FireEnergyShieldBypass"] = 0,
["FireEnergyShieldRecoup"] = 0,
["FireGuardAbsorbRate"] = 0,
["FireHitAverage"] = 421.85,
["FireLifeRecoup"] = 0,
["FireManaEffectiveLife"] = 6728,
["FireManaRecoup"] = 0,
["FireMaxBase"] = 25.2,
["FireMaximumHitTaken"] = 63711,
["FireMinBase"] = 16.8,
["FireMindOverMatter"] = 0,
["FireMoMHitPool"] = 6728,
["FireRecoupableDamageTaken"] = 1572,
["FireResist"] = 75,
["FireResistOver75"] = 0,
["FireResistOverCap"] = 9,
["FireResistOverTime"] = 75,
["FireResistTakenHitMulti"] = 0.28,
["FireResistTotal"] = 84,
["FireSpellTakenHitMult"] = 0.8,
["FireTakenDamage"] = 1508.8935,
["FireTakenDotMult"] = 0.22,
["FireTakenHit"] = 297.4331,
["FireTakenHitMult"] = 0.1971,
["FireTakenReflect"] = 0.8,
["FireTotalHitPool"] = 8339,
["FireTotalPool"] = 8339,
["FiretakenFlat"] = 0,
["FistOfWarCooldown"] = 0,
["FistOfWarDamageEffect"] = 1,
["FlaskChargeGen"] = 0,
["FlaskChargeOnCritChance"] = 0,
["FlaskEffect"] = 0,
["FortificationEffect"] = 20,
["FortificationStacks"] = 20,
["FortificationStacksOver20"] = 0,
["FortifyDuration"] = 6,
["FreezeAvoidChance"] = 100,
["FreezeChance"] = 100,
["FreezeChanceOnCrit"] = 100,
["FreezeChanceOnHit"] = 100,
["FreezeDurationMod"] = 1.6,
["FrenzyCharges"] = 0,
["FrenzyChargesDuration"] = 10,
["FrenzyChargesMax"] = 3,
["FrenzyChargesMin"] = 0,
["FrostShieldDamageMitigation"] = 0,
["FrostShieldLife"] = 0,
["FullDPS"] = 0,
["FullDotDPS"] = 0,
["FullLifePercentage"] = 100,
["Gear:Armour"] = 215,
["Gear:EnergyShield"] = 444,
["Gear:Evasion"] = 1065,
["Gear:Ward"] = 0,
["GemHasLevel"] = true,
["GemHasQuality"] = true,
["GemLevel"] = 23,
["GemQuality"] = 10,
["GhostShrouds"] = 0,
["GlobalWarcryUptimeRatio"] = 0,
["GuardSkillActive"] = false,
["HitChance"] = 100,
["IgniteAvoidChance"] = 10,
["IgniteChance"] = 10,
["IgniteChanceOnCrit"] = 10,
["IgniteChanceOnHit"] = 10,
["IgniteChancePerHit"] = 10,
["IgniteDPS"] = 279.3668,
["IgniteDamage"] = 1197.2862,
["IgniteDotMulti"] = 1.19,
["IgniteDuration"] = 4.2857,
["IgniteEffMult"] = 1.1,
["IgniteFireMax"] = 281,
["IgniteFireMin"] = 187,
["IgniteRollAverage"] = 53.3333,
["IgniteStackPotential"] = 1.1429,
["IgniteStacksMax"] = 1,
["IgniteTotalMax"] = 281,
["IgniteTotalMin"] = 187,
["ImpaleAvoidChance"] = 0,
["ImpaleChance"] = 0,
["ImpaleChanceOnCrit"] = 0,
["ImpaleDuration"] = 10.395,
["ImpaleDurationMod"] = 1,
["InspirationCharges"] = 5,
["InspirationChargesMax"] = 5,
["Int"] = 430,
["InterruptStunAvoidChance"] = 0,
["KnockbackChance"] = 0,
["KnockbackChanceOnCrit"] = 0,
["KnockbackChanceOnHit"] = 0,
["Life"] = 6728,
["LifeCancellableReservation"] = 100,
["LifeCost"] = 0,
["LifeDegen"] = 0,
["LifeFlaskChargeGen"] = 0,
["LifeFlaskCharges"] = 45,
["LifeFlaskRecovery"] = 1040,
["LifeHasCost"] = false,
["LifeHitPool"] = 6728,
["LifeLeech"] = 0,
["LifeLeechDuration"] = 0,
["LifeLeechGainRate"] = 0,
["LifeLeechInstanceRate"] = 134.56,
["LifeLeechInstances"] = 0,
["LifeLeechInstant"] = 0,
["LifeLeechInstantProportion"] = 0,
["LifeLeechInstantRate"] = 0,
["LifeLeechPerHit"] = 0,
["LifeLeechRate"] = 0,
["LifeOnBlock"] = 0,
["LifeOnHit"] = 0,
["LifeOnHitRate"] = 0,
["LifeOnKill"] = 0,
["LifeOnSuppress"] = 0,
["LifePerSecondCost"] = 0,
["LifePerSecondHasCost"] = false,
["LifePercentCost"] = 0,
["LifePercentHasCost"] = false,
["LifePercentPerSecondCost"] = 0,
["LifePercentPerSecondHasCost"] = false,
["LifeRecoup"] = 0,
["LifeRecoupRecoveryAvg"] = 0,
["LifeRecoupRecoveryMax"] = 0,
["LifeRecoverable"] = 6728,
["LifeRecovery"] = 0,
["LifeRecoveryRateMod"] = 1,
["LifeRegen"] = 724.5,
["LifeRegenInc"] = 0,
["LifeRegenPercent"] = 10.8,
["LifeRegenRecovery"] = 724.5,
["LifeReservationEfficiency"] = 0,
["LifeReserved"] = 0,
["LifeReservedPercent"] = 0,
["LifeUncancellableReservation"] = 0,
["LifeUnreserved"] = 6728,
["LifeUnreservedPercent"] = 100,
["LightRadiusInc"] = 10,
["LightRadiusMod"] = 1.1,
["LightningAegis"] = 0,
["LightningAegisDisplay"] = 0,
["LightningAfterReductionTakenHitMulti"] = 0.8,
["LightningAttackTakenHitMult"] = 0.8,
["LightningBaseTakenHitMult"] = 0.1971,
["LightningCritAverage"] = 0,
["LightningDamageReduction"] = 12,
["LightningDotEHP"] = 37904.5455,
["LightningEffectiveAppliedArmour"] = 0,
["LightningEnemyDamage"] = 1508.8935,
["LightningEnemyDamageMult"] = 0.664,
["LightningEnemyOverwhelm"] = 0,
["LightningEnemyPen"] = 3,
["LightningEnergyShieldBypass"] = 0,
["LightningEnergyShieldRecoup"] = 0,
["LightningGuardAbsorbRate"] = 0,
["LightningHitAverage"] = 0,
["LightningLifeRecoup"] = 0,
["LightningManaEffectiveLife"] = 6728,
["LightningManaRecoup"] = 0,
["LightningMaxBase"] = 0,
["LightningMaximumHitTaken"] = 63711,
["LightningMinBase"] = 0,
["LightningMindOverMatter"] = 0,
["LightningMoMHitPool"] = 6728,
["LightningRecoupableDamageTaken"] = 1572,
["LightningResist"] = 75,
["LightningResistOver75"] = 0,
["LightningResistOverCap"] = 11,
["LightningResistOverTime"] = 75,
["LightningResistTakenHitMulti"] = 0.28,
["LightningResistTotal"] = 86,
["LightningSpellTakenHitMult"] = 0.8,
["LightningTakenDamage"] = 1508.8935,
["LightningTakenDotMult"] = 0.22,
["LightningTakenHit"] = 297.4331,
["LightningTakenHitMult"] = 0.1971,
["LightningTakenReflect"] = 0.8,
["LightningTotalHitPool"] = 8339,
["LightningTotalPool"] = 8339,
["LightningtakenFlat"] = 0,
["LootQuantityNormalEnemies"] = 0,
["LootRarityMagicEnemies"] = 0,
["LowLifePercentage"] = 50,
["LowestAttribute"] = 135,
["LowestOfArmourAndEvasion"] = 1745,
["LowestOfMaximumLifeAndMaximumMana"] = 1391,
["Mana"] = 1391,
["ManaCancellableReservation"] = 100,
["ManaCost"] = 90,
["ManaCostPayablePool"] = 167,
["ManaCostRaw"] = 89.9636,
["ManaDegen"] = 0,
["ManaFlaskChargeGen"] = 0,
["ManaHasCost"] = true,
["ManaLeech"] = 0,
["ManaLeechDuration"] = 0,
["ManaLeechGainRate"] = 0,
["ManaLeechInstanceRate"] = 27.82,
["ManaLeechInstances"] = 0,
["ManaLeechInstant"] = 0,
["ManaLeechInstantProportion"] = 0,
["ManaLeechInstantRate"] = 0,
["ManaLeechPerHit"] = 0,
["ManaLeechRate"] = 0,
["ManaOnBlock"] = 0,
["ManaOnHit"] = 0,
["ManaOnHitRate"] = 0,
["ManaOnKill"] = 0,
["ManaPerSecondCost"] = 240,
["ManaPerSecondHasCost"] = true,
["ManaPercentCost"] = 0,
["ManaPercentHasCost"] = false,
["ManaPercentPerSecondCost"] = 0,
["ManaPercentPerSecondHasCost"] = false,
["ManaRecoup"] = 1,
["ManaRecoupRecoveryAvg"] = 9.5276,
["ManaRecoupRecoveryMax"] = 24.03,
["ManaRecovery"] = 0,
["ManaRecoveryRateMod"] = 1,
["ManaRegen"] = 85.2,
["ManaRegenInc"] = 143,
["ManaRegenPercent"] = 6.1,
["ManaRegenRecovery"] = 85.2,
["ManaReservationEfficiency"] = 0,
["ManaReserved"] = 1224,
["ManaReservedPercent"] = 87.9942,
["ManaUncancellableReservation"] = 0,
["ManaUnreserved"] = 167,
["ManaUnreservedPercent"] = 12.0058,
["MaxEnergyShieldLeechInstance"] = 161.1,
["MaxEnergyShieldLeechRate"] = 161.1,
["MaxLifeLeechInstance"] = 672.8,
["MaxLifeLeechRate"] = 1345.6,
["MaxLifeLeechRatePercent"] = 20,
["MaxManaLeechInstance"] = 139.1,
["MaxManaLeechRate"] = 278.2,
["MaxOffensiveWarcryEffect"] = 1,
["MaximumBrittle"] = 6,
["MaximumChill"] = 30,
["MaximumFortification"] = 20,
["MaximumLifeManaDifference"] = 5337,
["MaximumSap"] = 20,
["MaximumScorch"] = 30,
["MaximumShock"] = 50,
["MeleeEvadeChance"] = 13,
["MeleeEvasion"] = 1745,
["MeleeNotHitChance"] = 13,
["MinimumBypass"] = 0,
["MinimumFortification"] = 0,
["MinionAllyDamageMitigation"] = 0,
["MissingChaosResist"] = 7,
["MissingColdResist"] = 0,
["MissingFireResist"] = 0,
["MissingLightningResist"] = 0,
["MissingTotemChaosResist"] = 55,
["MissingTotemColdResist"] = 35,
["MissingTotemFireResist"] = 35,
["MissingTotemLightningResist"] = 35,
["MissingUnreservedLifePercent"] = 0,
["MovementSpeedMod"] = 1.89,
["NumberOfDamagingHits"] = 4.5762,
["NumberOfMitigatedDamagingHits"] = 5.2049,
["OffensiveWarcryEffect"] = 1,
["OnlySharedMindOverMatter"] = false,
["PhysicalAegis"] = 0,
["PhysicalAfterReductionTakenHitMulti"] = 0.8,
["PhysicalAttackTakenHitMult"] = 0.8,
["PhysicalBaseTakenHitMult"] = 0.512,
["PhysicalCritAverage"] = 0,
["PhysicalDamageReduction"] = 36,
["PhysicalDotEHP"] = 9476.1364,
["PhysicalEffectiveAppliedArmour"] = 2438,
["PhysicalEnemyDamage"] = 1508.8935,
["PhysicalEnemyDamageMult"] = 0.664,
["PhysicalEnemyOverwhelm"] = 0,
["PhysicalEnemyPen"] = 0,
["PhysicalEnergyShieldBypass"] = 0,
["PhysicalEnergyShieldRecoup"] = 0,
["PhysicalGuardAbsorbRate"] = 0,
["PhysicalHitAverage"] = 0,
["PhysicalLifeRecoup"] = 0,
["PhysicalManaEffectiveLife"] = 6728,
["PhysicalManaRecoup"] = 0,
["PhysicalMaxBase"] = 0,
["PhysicalMaximumHitTaken"] = 18642,
["PhysicalMinBase"] = 0,
["PhysicalMindOverMatter"] = 0,
["PhysicalMoMHitPool"] = 6728,
["PhysicalRecoupableDamageTaken"] = 4080,
["PhysicalResist"] = 0,
["PhysicalResistTakenHitMulti"] = 1,
["PhysicalSpellTakenHitMult"] = 0.8,
["PhysicalTakenDamage"] = 1508.8935,
["PhysicalTakenDotMult"] = 0.88,
["PhysicalTakenHit"] = 772.5535,
["PhysicalTakenHitMult"] = 0.512,
["PhysicalTakenReflect"] = 0.8,
["PhysicalTotalHitPool"] = 8339,
["PhysicalTotalPool"] = 8339,
["PhysicaltakenFlat"] = 0,
["PoisonAvoidChance"] = 100,
["PoisonChanceOnCrit"] = 0,
["PoisonChanceOnHit"] = 0,
["PowerCharges"] = 0,
["PowerChargesDuration"] = 10,
["PowerChargesMax"] = 3,
["PowerChargesMin"] = 0,
["PreBifurcateCritChance"] = 2.1,
["PreEffectiveCritChance"] = 2.1,
["ProjectileBlockChance"] = 24,
["ProjectileEvadeChance"] = 13,
["ProjectileEvasion"] = 1745,
["ProjectileNotHitChance"] = 13,
["RadianceSentinelAllyDamageMitigation"] = 0,
["RageCost"] = 0,
["RageDegen"] = 0,
["RageHasCost"] = false,
["RageRecovery"] = 0,
["RageRegen"] = 0,
["RageRegenInc"] = 0,
["RageRegenPercent"] = 0,
["RageRegenRecovery"] = 0,
["RallyingHitEffect"] = 1,
["RemovableEnduranceCharges"] = 3,
["RemovableFortification"] = 20,
["RemovableFrenzyCharges"] = 0,
["RemovablePowerCharges"] = 0,
["RemovableTotalCharges"] = 3,
["Repeats"] = 1,
["ReqDex"] = 111,
["ReqDexString"] = 111,
["ReqInt"] = 188,
["ReqIntString"] = 188,
["ReqStr"] = 155,
["ReqStrString"] = 155,
["ReservationDPS"] = 0,
["ReservationDpsMultiplier"] = 1,
["RuthlessBlowAilmentEffect"] = 1,
["RuthlessBlowAilmentMultiplier"] = 1,
["RuthlessBlowChance"] = 0,
["RuthlessBlowHitEffect"] = 1,
["RuthlessBlowHitMultiplier"] = 1,
["RuthlessBlowMaxCount"] = 0,
["SapAvoidChance"] = 10,
["SapChanceOnCrit"] = 0,
["SapChanceOnHit"] = 0,
["ScaledDamageEffect"] = 1,
["ScorchAvoidChance"] = 10,
["ScorchChanceOnCrit"] = 0,
["ScorchChanceOnHit"] = 0,
["SecondMinimalMaximumHitTaken"] = 39580,
["SelfBleedDuration"] = 100,
["SelfBleedEffect"] = 100,
["SelfBlindDuration"] = 100,
["SelfBrittleDuration"] = 100,
["SelfBrittleEffect"] = 100,
["SelfChillDuration"] = 100,
["SelfChillEffect"] = 100,
["SelfFreezeDuration"] = 100,
["SelfFreezeEffect"] = 100,
["SelfIgniteDuration"] = 100,
["SelfIgniteEffect"] = 100,
["SelfPoisonDuration"] = 100,
["SelfPoisonEffect"] = 100,
["SelfSapDuration"] = 100,
["SelfSapEffect"] = 100,
["SelfScorchDuration"] = 100,
["SelfScorchEffect"] = 100,
["SelfShockDuration"] = 100,
["SelfShockEffect"] = 100,
["SelfStunChance"] = 44.867,
["ShieldBlockChance"] = 24,
["ShockAvoidChance"] = 10,
["ShockChance"] = 10,
["ShockChanceOnCrit"] = 10,
["ShockChanceOnHit"] = 10,
["ShowBlockEffect"] = true,
["ShowBurst"] = false,
["SilenceAvoidChance"] = 100,
["SiphoningCharges"] = 0,
["SiphoningChargesMax"] = 0,
["SoulCost"] = 0,
["SoulHasCost"] = false,
["SoulLinkMitigation"] = 0,
["Spec:ArmourInc"] = 20,
["Spec:EnergyShieldInc"] = 114,
["Spec:EvasionInc"] = 25,
["Spec:LifeInc"] = 201,
["Spec:ManaInc"] = 43,
["SpectreAllyDamageMitigation"] = 0,
["Speed"] = 2.6667,
["SpellBlockChance"] = 0,
["SpellBlockChanceMax"] = 75,
["SpellBlockChanceOverCap"] = 0,
["SpellDodgeChance"] = 0,
["SpellDodgeChanceOverCap"] = 0,
["SpellNotHitChance"] = 0,
["SpellProjectileBlockChance"] = 0,
["SpellProjectileNotHitChance"] = 0,
["SpellSuppressionChance"] = 0,
["SpellSuppressionChanceOverCap"] = 0,
["SpellSuppressionEffect"] = 40,
["SpellTakenHitMult"] = 0.8,
["SpiritCharges"] = 0,
["SpiritChargesMax"] = 0,
["SpiritInfusions"] = 0,
["SpiritInfusionsMax"] = 0,
["StoneGolemAllyDamageMitigation"] = 0,
["Str"] = 207,
["StunAvoidChance"] = 0,
["StunDuration"] = 0.363,
["StunThreshold"] = 6728,
["TheoreticalMaxOffensiveWarcryEffect"] = 1,
["TheoreticalOffensiveWarcryEffect"] = 1,
["Time"] = 0.375,
["TinctureEffect"] = 0,
["TinctureLimit"] = 1,
["TotalAttr"] = 772,
["TotalCharges"] = 3,
["TotalDPS"] = 211560.4773,
["TotalDot"] = 763259.9023,
["TotalDotCalcSection"] = 763259.9023,
["TotalDotDPS"] = 763539.2691,
["TotalDotInstance"] = 763259.9023,
["TotalEHP"] = 54887.6316,
["TotalEnergyShieldPseudoRecoup"] = 0,
["TotalEnergyShieldRecoupRecovery"] = 0,
["TotalLifePseudoRecoup"] = 0,
["TotalLifeRecoupRecovery"] = 0,
["TotalManaPseudoRecoup"] = 0,
["TotalManaRecoupRecovery"] = 96.12,
["TotalMax"] = 95202.305,
["TotalMin"] = 63468.053,
["TotalNumberOfHits"] = 5.5667,
["TotemAllyDamageMitigation"] = 0,
["TotemChaosResist"] = 20,
["TotemChaosResistOverCap"] = 0,
["TotemChaosResistTotal"] = 20,
["TotemColdResist"] = 40,
["TotemColdResistOverCap"] = 0,
["TotemColdResistTotal"] = 40,
["TotemDuration"] = 0,
["TotemDurationMod"] = 1,
["TotemFireResist"] = 40,
["TotemFireResistOverCap"] = 0,
["TotemFireResistTotal"] = 40,
["TotemLightningResist"] = 40,
["TotemLightningResistOverCap"] = 0,
["TotemLightningResistTotal"] = 40,
["TripleDamageChance"] = 0,
["TripleDamageChanceOnCrit"] = 0,
["TripleDamageEffect"] = 0,
["UntypedNotHitChance"] = 0,
["UtilityFlaskChargeGen"] = 0,
["VaalArcticArmourLife"] = 0,
["VaalArcticArmourMitigation"] = 0,
["VaalRejuvenationTotemAllyDamageMitigation"] = 0,
["VoidSpawnAllyDamageMitigation"] = 0,
["WarcryPower"] = 20,
["Ward"] = 0,
["WardRechargeDelay"] = 2,
["WithBleedDPS"] = 211560.4773,
["WithDotDPS"] = 974820.3797,
["WithIgniteDPS"] = 211839.8441,
["WithPoisonDPS"] = 211560.4773,
["WitherEffectOnSelf"] = 100,
["allMult"] = 1,
["anyRecoup"] = 1,
["ehpSectionAnySpecificTypes"] = false,
["enemyBlockChance"] = 0,
["enemySkillTime"] = 1.0938,
["impaleStoredHitAvg"] = 0,
["noSplitEvade"] = true,
["preventedLifeLoss"] = 0,
["preventedLifeLossBelowHalf"] = 0,
["preventedLifeLossTotal"] = 0,
["sharedAegis"] = 0,
["sharedElementalAegis"] = 0,
["sharedGuardAbsorbRate"] = 0,
["sharedManaEffectiveLife"] = 6728,
["sharedMindOverMatter"] = 0,
["sharedMoMHitPool"] = 6728,
["showDebuffExpirationModifier"] = false,
["specificTypeAvoidance"] = false,
["totalEnemyDamage"] = 6638.8622,
["totalEnemyDamageIn"] = 9860,
["totalTakenDamage"] = 6638.8622,
["totalTakenHit"] = 1819.2945,
}

}