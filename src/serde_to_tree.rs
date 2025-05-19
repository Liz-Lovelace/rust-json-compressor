use crate::tree_structs::{
    ArrayNode, AtomicValue, AtomicsNode, Node, NumberNode, ObjectNode, StringNode,
};
use serde_json::Value;
use std::collections::BTreeMap;

pub fn tree_from_serde_value(value: &Value) -> Box<Node> {
    match value {
        Value::Null => Box::new(Node::Atomics(
            AtomicsNode::new(AtomicValue::Null)
        )),
        Value::Bool(true) => Box::new(Node::Atomics(
            AtomicsNode::new(AtomicValue::True)
        )),
        Value::Bool(false) => Box::new(Node::Atomics(
            AtomicsNode::new(AtomicValue::False)
        )),
        Value::Number(n) => Box::new(Node::Number(
            NumberNode::new(n.as_f64().unwrap_or(0.0))
        )),
        Value::String(s) => Box::new(Node::String(
            StringNode::new(s.clone())
        )),
        Value::Array(arr) => {
            // Process all array items 
            let mut items = Vec::new();
            for item in arr {
                let child_node = tree_from_serde_value(item);
                items.push(child_node);
            }
            
            // Create the array node with all items
            Box::new(Node::Array(ArrayNode::new(items)))
        },
        Value::Object(obj) => {
            // Process all key-value pairs
            let mut key_values = BTreeMap::new();
            for (key, val) in obj {
                let child_node = tree_from_serde_value(val);
                key_values.insert(StringNode::new(key.clone()), child_node);
            }
            
            // Create the object node with all key-values
            let mut object_node = ObjectNode::new();
            object_node.key_values = key_values;
            Box::new(Node::Object(object_node))
        },
    }
} 