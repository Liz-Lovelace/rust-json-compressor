use std::str::Chars;
use std::iter::Peekable;

pub struct Parser<'a> {
    chars: Peekable<Chars<'a>>,
}

impl<'a> Parser<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            chars: input.chars().peekable(),
        }
    }

    pub fn read_until(&mut self, delimiter: char) -> String {
        let mut result = String::new();
        while let Some(c) = self.chars.next() {
            if c == delimiter {
                break;
            }
            result.push(c);
        }
        result
    }

    pub fn read_node_type(&mut self) -> String {
        let known_types = [
            "ObjectNode", 
            "ArrayNode", 
            "NumberNode", 
            "AtomicsNode", 
            "StringNode", 
            "ArrayOfSingleType"
        ];
        let mut buffer = String::new();
        
        while let Some(&c) = self.chars.peek() {
            // Add character to buffer
            buffer.push(self.chars.next().unwrap());
            
            // Check if buffer matches any known type
            for &node_type in known_types.iter() {
                if buffer == node_type {
                    return buffer;
                }
            }
            
            // If buffer is longer than the longest type and still no match, something's wrong
            if buffer.len() > "ArrayOfSingleType".len() {
                break;
            }
        }
        buffer
    }

    pub fn expect_char(&mut self, expected: char) -> Result<(), String> {
        if let Some(c) = self.chars.next() {
            if c == expected {
                Ok(())
            } else {
                Err(format!("Expected '{}', found '{}'", expected, c))
            }
        } else {
            Err(format!("Expected '{}', found end of input", expected))
        }
    }

    pub fn consume_char(&mut self) -> Option<char> {
        self.chars.next()
    }

    pub fn skip_char(&mut self) {
        let _ = self.chars.next();
    }

    pub fn has_more(&mut self) -> bool {
        self.chars.peek().is_some()
    }

    pub fn peek(&mut self) -> Option<&char> {
        self.chars.peek()
    }

    // Read a string with escape handling until an unescaped delimiter
    pub fn read_escaped_string(&mut self, delimiter: char) -> String {
        let mut result = String::new();
        let mut is_escaped = false;
        
        while let Some(c) = self.consume_char() {
            if is_escaped {
                result.push(c);
                is_escaped = false;
            } else if c == '\\' {
                is_escaped = true;
            } else if c == delimiter && !is_escaped {
                break;
            } else {
                result.push(c);
            }
        }
        
        result
    }
} 