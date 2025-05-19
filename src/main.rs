mod compressor;
mod testbench;
mod tree_structs;
mod serde_to_tree;
mod json_from_tree;
mod serialize_node_tree;
mod jsn_parsing;
mod parse_utils;
mod optimize_tree;
use std::fs;
use std::path::Path;
mod heuristic_nodes {
    pub mod ArrayOfSingleType;
}
use heuristic_nodes::ArrayOfSingleType::ArrayOfSingleTypeNode;

fn main() {
    // Define an array of test files - comment out files you don't want to test
    let test_files = [
        // "test_jsons/simple_number.json",
        // "test_jsons/simple_string.json",
        // "test_jsons/simple_tree.json",
        // "test_jsons/flat_products_array.json",
        // "test_jsons/flat_products_array_two_types.json",
        // "test_jsons/flat_products_array_two_types_longer.json",
        "test_jsons/array_of_numbers.json",
    ];
    
    // Process each test file
    for &file_path in &test_files {
        process_test_file(file_path);
    }
    
    println!("Tests completed :3");
}

fn process_test_file(file_path: &str) {
    let path = Path::new(file_path);
    
    // Skip if file doesn't exist
    if !path.exists() {
        println!("File not found: {}", file_path);
        return;
    }
    
    // Read the file
    match fs::read_to_string(path) {
        Ok(content) => {
            testbench::test_json_string(&content, file_path);
        },
        Err(e) => {
            println!("Error reading file {}: {}", file_path, e);
        }
    }
}