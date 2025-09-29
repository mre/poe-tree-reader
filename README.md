# Tree.lua Rust Types

This project provides Rust type definitions for deserializing the PathFinding/PoE passive skill tree data from `tree.lua` using `mlua` and serde.

## Structure

The main types defined in `src/tree_types.rs`:

- **PassiveTree**: Root structure containing all tree data
- **Class**: Character classes with base attributes and ascendancies
- **Group**: Node groups with positions and orbits
- **Node**: Individual passive skill nodes with stats, connections, masteries, etc.
- **NodeId**: Helper type that handles both string and integer node IDs
- **Constants**: Game constants like orbit radii
- **Points**: Total and ascendancy point information

## Known Issues

The mlua serde implementation has some limitations with the `untagged` enum pattern for NodeId deserialization. The NodeId type uses a custom Visitor pattern to handle both strings and integers, but mlua's serde bridge may not fully support this in all contexts.

To work around this, some fields are currently skipped (`assets`, `skillSprites`, `jewelSlots`) which use formats not fully compatible with straightforward deserialization.

## Usage

```rust
use mlua::{Lua, LuaSerdeExt};
use std::fs;
use tree_types::PassiveTree;

let lua_content = fs::read_to_string("tree/tree.lua")?;
let lua = Lua::new();
let value = lua.load(&lua_content).eval()?;
let tree: PassiveTree = lua.from_value(value)?;
```

## Dependencies

- `mlua` 0.10 with `lua54`, `vendored`, and `serialize` features
- `serde` 1.0 with derive feature
- `serde_json` 1.0 for flexible value handling