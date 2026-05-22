mod testbench;
mod compressor;
use std::fs;
use std::path::Path;

fn main() {
    // Comment out files you don't want to test
    let test_files = [
        // "test_jsons/simple_number.json",
        // "test_jsons/simple_string.json",
        // "test_jsons/simple_tree.json",
        // "test_jsons/flat_products_array.json",
        // "test_jsons/flat_products_array_two_types.json",
        // "test_jsons/flat_products_array_two_types_longer.json",
        // "test_jsons/array_of_numbers.json",
        "test_jsons/nested_array_of_strings.json",
    ];
    
    for &file_path in &test_files {
        process_test_file(file_path);
    }
    
    println!("Tests completed :3");
}

fn process_test_file(file_path: &str) {
    let path = Path::new(file_path);
    let content = fs::read_to_string(path).unwrap();
    testbench::test_json_string(&content, file_path);
}