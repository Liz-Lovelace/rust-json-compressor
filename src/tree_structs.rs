use std::collections::BTreeMap;
use std::fmt;
use uuid::Uuid;
use colored::*;
use std::cmp::Ordering;
use crate::ArrayOfSingleTypeNode;

#[derive(Debug, Clone, PartialEq)]
pub enum AtomicValue {
    Null,
    True,
    False,
}

#[derive(Clone)]
pub enum Node {
    Object(ObjectNode),
    Array(ArrayNode),
    Number(NumberNode),
    Atomics(AtomicsNode),
    String(StringNode),
    ArrayOfSingleType(ArrayOfSingleTypeNode),
}

#[derive(Clone, Debug)]
pub struct ObjectNode {
    pub key_values: BTreeMap<StringNode, Box<Node>>,
}

#[derive(Clone, Debug)]
pub struct ArrayNode {
    pub items: Vec<Box<Node>>,
}

#[derive(Debug, Clone)]
pub struct NumberNode {
    pub value: f64,
}

#[derive(Debug, Clone)]
pub struct AtomicsNode {
    pub value: AtomicValue,
}

#[derive(Debug, Clone)]
pub struct StringNode {
    pub value: String,
}

// Implementation blocks for constructors
impl ObjectNode {
    pub fn new() -> Self {
        Self {
            key_values: BTreeMap::new(),
        }
    }

    fn summary(&self) -> String {
        format!("{}", "Object".cyan())
    }
}

impl ArrayNode {
    pub fn new(items: Vec<Box<Node>>) -> Self {
        Self {
            items,
        }
    }

    fn summary(&self) -> String {
        format!("{}", "Array".cyan())
    }
}

impl NumberNode {
    pub fn new(value: f64) -> Self {
        Self { value }
    }

    fn summary(&self) -> String {
        format!("{} {}", "Number".cyan(), self.value.to_string().dimmed())
    }
}

impl AtomicsNode {
    pub fn new(value: AtomicValue) -> Self {
        Self { value }
    }

    fn summary(&self) -> String {
        let value_str = match self.value {
            AtomicValue::Null => "null".dimmed(),
            AtomicValue::True => "true".dimmed(),
            AtomicValue::False => "false".dimmed(),
        };
        format!("{} {}", "Atomic".cyan(), value_str)
    }
}

impl StringNode {
    pub fn new(value: String) -> Self {
        Self {
            value,
        }
    }

    fn summary(&self) -> String {
        let display_str = if self.value.len() > 40 {
            format!("\"{}...\"", &self.value[..37])
        } else {
            format!("\"{}\"", self.value)
        };
        format!("{} {}", "String".cyan(), display_str.dimmed())
    }
}

// Update Display implementation to use the summary methods
impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Node::Object(obj) => write!(f, "{}", obj.summary()),
            Node::Array(arr) => write!(f, "{}", arr.summary()),
            Node::Number(num) => write!(f, "{}", num.summary()),
            Node::Atomics(atom) => write!(f, "{}", atom.summary()),
            Node::String(s) => write!(f, "{}", s.summary()),
            Node::ArrayOfSingleType(arr) => write!(f, "no summary for ArrayOfSingleType"),
        }
    }
}

impl fmt::Debug for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Node::Object(obj) => {
                if f.alternate() {
                    writeln!(f, "{}", obj.summary())?;
                    for (key, value) in &obj.key_values {
                        writeln!(f, "  {}: {:?}", key, value)?;
                    }
                    Ok(())
                } else {
                    write!(f, "{}", obj.summary())
                }
            },
            Node::Array(arr) => {
                if f.alternate() {
                    writeln!(f, "{}", arr.summary())?;
                    for (i, item) in arr.items.iter().enumerate() {
                        if i >= 10 && arr.items.len() > 12 {
                            writeln!(f, "  ... ({} more items)", arr.items.len() - i)?;
                            break;
                        }
                        writeln!(f, "  [{}]: {:?}", i, item)?;
                    }
                    Ok(())
                } else {
                    write!(f, "{}", arr.summary())
                }
            },
            Node::Number(num) => write!(f, "{}", num.summary()),
            Node::Atomics(atom) => write!(f, "{}", atom.summary()),
            Node::String(s) => write!(f, "{}", s.summary()),
            Node::ArrayOfSingleType(arr) => write!(f, "{}", "no summary for ArrayOfSingleType"),
        }
    }
}

// Update recursive_print to show all array items and recursively display their contents
impl Node {
    pub fn recursive_print(&self, indent: usize) {
        let indentation = " ".repeat(indent);
        
        match self {
            Node::Object(obj) => {
                println!("{}{}", indentation, obj.summary());
                for (key, value) in &obj.key_values {
                    println!("{}  - {}:", indentation, key.summary());
                    value.recursive_print(indent + 4);
                }
            },
            Node::Array(arr) => {
                println!("{}{}", indentation, arr.summary());
                
                // Always show all array items
                for (i, item) in arr.items.iter().enumerate() {
                    print!("{}  - ", indentation);
                    
                    // For array elements, don't just print inline, but recursively print
                    match &**item {
                        Node::Object(obj) => {
                            // For objects, print the summary then recursively print their contents
                            println!("{}", obj.summary());
                            for (key, value) in &obj.key_values {
                                println!("{}      - {}:", indentation, key.summary());
                                value.recursive_print(indent + 8);
                            }
                        },
                        Node::Array(nested_arr) => {
                            // For nested arrays, recursively print their contents
                            println!("{}", nested_arr.summary());
                            for nested_item in &nested_arr.items {
                                print!("{}      - ", indentation);
                                nested_item.recursive_print(indent + 8);
                            }
                        },
                        // For simple values, just print their summary inline
                        Node::Number(num) => println!("{}", num.summary()),
                        Node::Atomics(atom) => println!("{}", atom.summary()),
                        Node::String(s) => println!("{}", s.summary()),
                        Node::ArrayOfSingleType(arr) => println!("{}", "no summary for ArrayOfSingleType"),
                    }
                }
            },
            Node::Number(num) => println!("{}{}", indentation, num.summary()),
            Node::Atomics(atom) => println!("{}{}", indentation, atom.summary()),
            Node::String(s) => println!("{}{}", indentation, s.summary()),
            Node::ArrayOfSingleType(arr) => println!("{}{}", indentation, "no summary for ArrayOfSingleType"),
        }
    }
}

// Add these implementations to enable StringNode as a key in BTreeMap
impl Ord for StringNode {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl PartialOrd for StringNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for StringNode {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for StringNode {}

// Add Display implementation for StringNode
impl fmt::Display for StringNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value)
    }
} 