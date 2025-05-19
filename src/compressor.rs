use serde_json::{Value, Map, json};
use std::collections::HashMap;
use std::any::type_name;
use crate::serde_to_tree::tree_from_serde_value;
use crate::serialize_node_tree::{serialize, deserialize};
use crate::json_from_tree::json_from_tree;
use crate::jsn_parsing::JsnSerialize;
use crate::optimize_tree::optimize_tree;

fn type_of<T>(_: &T) -> &'static str {
    type_name::<T>()
}

pub fn compress_object(obj: Value) -> String {
    let mut tree = tree_from_serde_value(&obj);
    
    println!("tree before compression:");
    tree.recursive_print(0);
    println!("");
    
    // Optimize the tree
    optimize_tree(&mut tree);
    
    println!("tree after compression:");
    tree.recursive_print(0);
    println!("");
    
    // Serialize the tree structure
    let serialized = serialize(&tree);
    println!("jsn:");
    println!("{}", serialized);
    println!("");
    
    serialized
}

pub fn decompress_jsn(compressed: &str) -> String {
    match deserialize(compressed) {
        Ok(node) => {
            println!("tree after decompression:");
            node.recursive_print(0);
            println!("");
            
            // Convert back to JSON string
            let json_str = json_from_tree(&node);
            println!("json:");
            println!("{}", json_str);
            println!("");
            
            json_str
        },
        Err(e) => {
            eprintln!("Error deserializing JSN: {}", e);
            compressed.to_string() // Return original if parsing fails
        }
    }
}
