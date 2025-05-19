use crate::tree_structs::{Node, AtomicValue};

// Convert a Node tree back to a JSON string
pub fn json_from_tree(node: &Box<Node>) -> String {
    match &**node {
        Node::Object(obj) => {
            let mut result = String::from("{");
            
            for (index, (key, value)) in obj.key_values.iter().enumerate() {
                // Add the key (always a string in JSON)
                result.push('"');
                result.push_str(&key.value);
                result.push_str("\":");
                
                // Add the value
                result.push_str(&json_from_tree(value));
                
                // Add comma if not the last item
                if index < obj.key_values.len() - 1 {
                    result.push(',');
                }
            }
            
            result.push('}');
            result
        },
        Node::Array(arr) => {
            let mut result = String::from("[");
            
            for (index, item) in arr.items.iter().enumerate() {
                result.push_str(&json_from_tree(item));
                
                // Add comma if not the last item
                if index < arr.items.len() - 1 {
                    result.push(',');
                }
            }
            
            result.push(']');
            result
        },
        Node::Number(num) => {
            // Format number without trailing zeros for integers
            if num.value.fract() == 0.0 {
                format!("{}", num.value as i64)
            } else {
                format!("{}", num.value)
            }
        },
        Node::Atomics(atom) => {
            match atom.value {
                AtomicValue::Null => "null".to_string(),
                AtomicValue::True => "true".to_string(),
                AtomicValue::False => "false".to_string(),
            }
        },
        Node::String(s) => {
            // Escape special characters for JSON
            let escaped = s.value
                .replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('\n', "\\n")
                .replace('\r', "\\r")
                .replace('\t', "\\t");
            
            format!("\"{}\"", escaped)
        },
        _ => {
            panic!("Unknown node type. The heuristic node should convert to base tree nodes!");
        }
    }
} 