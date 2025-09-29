mod tree_types;

use mlua::{Lua, LuaSerdeExt};
use std::fs;
use tree_types::PassiveTree;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Loading tree.lua...");

    // Read the Lua file
    let lua_content = fs::read_to_string("tree/tree.lua")?;

    // Create Lua VM
    let lua = Lua::new();

    // Execute the Lua file and get the returned value
    println!("Parsing Lua content...");
    let value: mlua::Value = lua.load(&lua_content).eval()?;

    // Deserialize into our Rust types
    println!("Deserializing into Rust types...");
    let tree: PassiveTree = lua.from_value(value)?;

    // Print some basic info
    println!("\n=== Passive Skill Tree Info ===");
    println!("Tree name: {}", tree.tree);
    println!("Number of classes: {}", tree.classes.len());
    println!("Number of groups: {}", tree.groups.len());
    println!("Number of nodes: {}", tree.nodes.len());
    println!("Number of jewel slots: {}", tree.jewel_slots.len());
    println!("Number of extra images: {}", tree.extra_images.len());
    println!("Total points: {}", tree.points.total_points);
    println!("Ascendancy points: {}", tree.points.ascendancy_points);

    println!("\n=== Classes ===");
    for class in &tree.classes {
        println!("- {} (STR: {}, DEX: {}, INT: {})",
            class.name, class.base_str, class.base_dex, class.base_int);
        for asc in &class.ascendancies {
            println!("  → {}", asc.name);
        }
    }

    println!("\n=== Image Zoom Levels ===");
    for level in &tree.image_zoom_levels {
        println!("- {}", level);
    }

    // Show some node examples
    println!("\n=== Sample Nodes (first 5) ===");
    for (id, node) in tree.nodes.iter().take(5) {
        println!("Node ID: {}", id);
        if let Some(name) = &node.name {
            println!("  Name: {}", name);
        }
        if let Some(stats) = &node.stats {
            for stat in stats {
                println!("    - {}", stat);
            }
        }
        if let Some(is_mastery) = node.is_mastery {
            if is_mastery {
                println!("  [MASTERY NODE]");
            }
        }
        println!();
    }

    println!("✓ Successfully loaded and deserialized tree.lua!");

    Ok(())
}