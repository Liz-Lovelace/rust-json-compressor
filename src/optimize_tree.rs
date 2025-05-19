use crate::tree_structs::{Node, ArrayNode};
use crate::heuristic_nodes::ArrayOfSingleType::ArrayOfSingleTypeNode;

pub fn optimize_tree(node: &mut Node) {
    match node {
        Node::Object(obj) => {
            for (_, value) in &mut obj.key_values {
                optimize_tree(value);
            }
        },
        Node::Array(arr) => {
            // First optimize all items in the array
            for item in &mut arr.items {
                optimize_tree(item);
            }
            
            // Then check if all items have the same type
            if !arr.items.is_empty() {
                let first_type = get_node_type(&arr.items[0]);
                let all_same_type = arr.items.iter().all(|item| get_node_type(item) == first_type);
                
                if all_same_type {
                    // Convert to ArrayOfSingleType
                    let items = std::mem::take(&mut arr.items);
                    *node = Node::ArrayOfSingleType(ArrayOfSingleTypeNode::new(first_type, items));
                }
            }
        },
        Node::ArrayOfSingleType(arr) => {
            for item in &mut arr.items {
                optimize_tree(item);
            }
        },
        // These types don't contain other nodes, so no recursion needed
        Node::String(_) | Node::Number(_) | Node::Atomics(_) => {}
    }
}

fn get_node_type(node: &Box<Node>) -> String {
    match &**node {
        Node::Object(_) => "Object".to_string(),
        Node::Array(_) => "Array".to_string(),
        Node::Number(_) => "Number".to_string(),
        Node::Atomics(_) => "Atomics".to_string(),
        Node::String(_) => "String".to_string(),
        Node::ArrayOfSingleType(_) => "ArrayOfSingleType".to_string(),
    }
} 