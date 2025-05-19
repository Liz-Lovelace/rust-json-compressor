use crate::tree_structs::Node;
use crate::jsn_parsing::JsnSerialize;
use crate::parse_utils::Parser;

#[derive(Debug, Clone)]
pub struct ArrayOfSingleTypeNode {
    pub items: Vec<Box<Node>>,
    pub type_of_all_items: String,
}

impl ArrayOfSingleTypeNode {
    pub fn new(type_of_all_items: String, items: Vec<Box<Node>>) -> Self {
        Self { items, type_of_all_items }
    }
}

impl JsnSerialize for ArrayOfSingleTypeNode {
    fn to_jsn(&self) -> String {
        let mut result = format!("ArrayOfSingleType{{{}}}", self.type_of_all_items);
        
        for item in &self.items {
            result.push_str(&item.to_jsn());
        }
        
        result.push(']');
        result
    }
}

pub fn parse_array_of_single_type(parser: &mut Parser) -> Result<Box<Node>, String> {
    let mut items = Vec::new();
    let type_name = parser.read_until('{');
    let mut parser = Parser::new(&type_name);
    let type_name = parser.read_until('{');
    Ok(Box::new(Node::ArrayOfSingleType(ArrayOfSingleTypeNode::new(type_name, items))))
}