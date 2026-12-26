# Lua states

Each file in `lua_states` holds what the Lua calculation knew about the player and the enemy just
before it worked out life (`life`) and defences (`defence`): modifiers, conditions, multipliers and
earlier results. `expected` holds the results that Lua then got. `matches_lua.rs` runs the Rust steps
from the same starting point and compares the results.

The test `saved_builds` starts from the build files instead and compares its results with the same
`expected`, so it covers items, the passive tree, configuration and buffs too. It leaves out the two
extra cases, because some of their lines are not in `ModCache.lua`.

There is one file for each build in `spec/TestBuilds/3.13`, and two extra cases that add custom
modifiers for rules that no sample build uses.

## Regenerating

Run this after a change to the Lua code or data. It needs LuaJIT and the `luautf8` rock.

```sh
root=$PWD
cd src
LUA_PATH="../runtime/lua/?.lua;../runtime/lua/?/init.lua;;" luajit \
	"$root/crates/pob-calc/tests/export_states.lua" "$root/crates/pob-calc/tests/lua_states" \
	"$root"/spec/TestBuilds/3.13/*.xml
```

A LuaJIT older than the one in the `Dockerfile` cannot load `src/Classes/CompareBuySimilar.lua`,
which uses `?.` and `..=`. Rewrite those lines in a scratch copy of the repository and run it there.

Modifiers from flasks and buffs can change order between runs. The results do not.
