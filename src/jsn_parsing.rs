use crate::tree_structs::{Node, ObjectNode, ArrayNode, NumberNode, AtomicsNode, StringNode, AtomicValue};
use crate::parse_utils::Parser;
use crate::heuristic_nodes::ArrayOfSingleType::parse_array_of_single_type;
use std::collections::BTreeMap;

// Define the JsnSerialize trait with both to_jsn and from_jsn methods
pub trait JsnSerialize {
    fn to_jsn(&self) -> String;
}

// Implement to_jsn for each node type
impl JsnSerialize for Node {
    fn to_jsn(&self) -> String {
        match self {
            Node::Object(node) => node.to_jsn(),
            Node::Array(node) => node.to_jsn(),
            Node::Number(node) => node.to_jsn(),
            Node::Atomics(node) => node.to_jsn(),
            Node::String(node) => node.to_jsn(),
            Node::ArrayOfSingleType(node) => node.to_jsn(),
        }
    }
}

// Implement to_jsn for each node type
impl JsnSerialize for ObjectNode {
    fn to_jsn(&self) -> String {
        let mut result = String::from("ObjectNode");
        
        for (index, (key, value)) in self.key_values.iter().enumerate() {
            result.push_str(&key.to_jsn());
            result.push_str(&value.to_jsn());
        }
        
        result.push('}');
        result
    }
}

impl JsnSerialize for ArrayNode {
    fn to_jsn(&self) -> String {
        let mut result = String::from("ArrayNode");
        
        for item in &self.items {
            result.push_str(&item.to_jsn());
        }
        
        result.push(']');
        result
    }
}

impl JsnSerialize for NumberNode {
    fn to_jsn(&self) -> String {
        format!("NumberNode{}n", self.value)
    }
}

impl JsnSerialize for AtomicsNode {
    fn to_jsn(&self) -> String {
        let value_str = match self.value {
            AtomicValue::Null => "null",
            AtomicValue::True => "true",
            AtomicValue::False => "false",
        };
        
        format!("AtomicsNode{}", value_str)
    }
}

impl JsnSerialize for StringNode {
    fn to_jsn(&self) -> String {
        // Escape any quotes in the original string
        let escaped_value = self.value.replace("\"", "\\\"");
        format!("StringNode{}\"", escaped_value)
    }
}

// Add deserialization functions that delegate to the appropriate parser based on node type
pub fn from_jsn(input: &str) -> Result<Box<Node>, String> {
    let mut parser = Parser::new(input);
    let node_type = parser.read_node_type();
    
    match node_type.as_str() {
        "ObjectNode" => parse_object_node(&mut parser),
        "ArrayNode" => parse_array_node(&mut parser),
        "NumberNode" => parse_number_node(&mut parser),
        "AtomicsNode" => parse_atomics_node(&mut parser),
        "StringNode" => parse_string_node(&mut parser),
        "ArrayOfSingleType" => parse_array_of_single_type(&mut parser),
        _ => Err(format!("Unknown node type: {}", node_type)),
    }
}

// Individual parsing functions for each node type
pub fn parse_object_node(parser: &mut Parser) -> Result<Box<Node>, String> {
    let mut obj = ObjectNode::new();
    let mut key_values = BTreeMap::new();
    
    // Check for empty object case first
    if parser.peek() == Some(&'}') {
        parser.skip_char(); // Skip closing brace
        return Ok(Box::new(Node::Object(obj)));
    }
    
    while parser.has_more() {
        // For each key-value pair
        if parser.peek() == Some(&'}') {
            break;
        }
        
        // Read the key
        let key_type = parser.read_node_type();
        if key_type != "StringNode" {
            return Err("Expected StringNode as object key".to_string());
        }
        
        // Parse the string key
        let key = parse_string_node(parser)?;
        
        // Parse the value
        let value_type = parser.read_node_type();
        let value = match value_type.as_str() {
            "ObjectNode" => parse_object_node(parser)?,
            "ArrayNode" => parse_array_node(parser)?,
            "NumberNode" => parse_number_node(parser)?,
            "AtomicsNode" => parse_atomics_node(parser)?,
            "StringNode" => parse_string_node(parser)?,
            "ArrayOfSingleType" => parse_array_of_single_type(parser)?,
            _ => return Err(format!("Unknown node type: {}", value_type)),
        };
        
        // Add to map
        if let Node::String(string_key) = *key {
            key_values.insert(string_key, value);
        } else {
            return Err("Expected StringNode as object key".to_string());
        }
    }
    
    // Skip closing brace
    parser.expect_char('}')?;
    
    obj.key_values = key_values;
    Ok(Box::new(Node::Object(obj)))
}

pub fn parse_array_node(parser: &mut Parser) -> Result<Box<Node>, String> {
    // Check for empty array case first
    if parser.peek() == Some(&']') {
        parser.skip_char(); // Skip closing bracket
        return Ok(Box::new(Node::Array(ArrayNode::new(vec![]))));
    }
    
    let mut items = Vec::new();
    
    while parser.has_more() {
        if parser.peek() == Some(&']') {
            break;
        }
        
        // Read the next node type to determine what parser to use
        let item_type = parser.read_node_type();
        let item = match item_type.as_str() {
            "ObjectNode" => parse_object_node(parser)?,
            "ArrayNode" => parse_array_node(parser)?,
            "NumberNode" => parse_number_node(parser)?,
            "AtomicsNode" => parse_atomics_node(parser)?,
            "StringNode" => parse_string_node(parser)?,
            _ => return Err(format!("Unknown node type: {}", item_type)),
        };
        
        items.push(item);
    }
    
    // Skip closing bracket
    parser.expect_char(']')?;
    
    Ok(Box::new(Node::Array(ArrayNode::new(items))))
}

pub fn parse_number_node(parser: &mut Parser) -> Result<Box<Node>, String> {
    let value_str = parser.read_until('n');
    
    match value_str.parse::<f64>() {
        Ok(value) => Ok(Box::new(Node::Number(NumberNode::new(value)))),
        Err(_) => Err(format!("Failed to parse number: {}", value_str)),
    }
}

pub fn parse_atomics_node(parser: &mut Parser) -> Result<Box<Node>, String> {
    let known_atomics = ["null", "true", "false"];
    let mut value_str = String::new();
    
    // Read until we've found a valid atomic value
    while let Some(&c) = parser.peek() {
        if c == ',' || c == '}' || c == ']' {
            break;
        }
        value_str.push(parser.consume_char().unwrap());
        
        // Check if we've found a known atomic value
        if known_atomics.contains(&value_str.as_str()) {
            break;
        }
    }
    
    let atomic_value = match value_str.as_str() {
        "null" => AtomicValue::Null,
        "true" => AtomicValue::True,
        "false" => AtomicValue::False,
        _ => return Err(format!("Invalid atomic value: {}", value_str)),
    };
    
    Ok(Box::new(Node::Atomics(AtomicsNode::new(atomic_value))))
}

pub fn parse_string_node(parser: &mut Parser) -> Result<Box<Node>, String> {
    let value = parser.read_escaped_string('"');
    
    Ok(Box::new(Node::String(StringNode::new(value))))
} 