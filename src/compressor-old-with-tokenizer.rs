use serde_json::{Value, Map, json};
use std::collections::HashMap;

pub fn compress_object(obj: Value) -> String {
    // Tokenize the keys in the object
    let tokens = tokenize(&obj);
    
    // Replace keys with tokens
    let (tokenized_obj, token_map) = replace_keys_with_tokens(obj, &tokens);
    
    // Create the compressed structure
    let compressed_obj = json!({
        "map": token_map,
        "obj": tokenized_obj
    });
    
    // Serialize to string
    serde_json::to_string(&compressed_obj).unwrap_or_else(|_| String::new())
}

pub fn decompress_jsn(compressed: &str) -> String {
    // Parse the compressed string
    let compressed_value: Value = match serde_json::from_str(compressed) {
        Ok(v) => v,
        Err(_) => return String::new(),
    };
    
    // Extract the map and object
    let map = match compressed_value.get("map") {
        Some(m) => m,
        None => return String::new(),
    };
    
    let obj = match compressed_value.get("obj") {
        Some(o) => o.clone(),
        None => return String::new(),
    };
    
    // Replace tokens with original keys
    let decompressed_obj = replace_tokens_with_keys(obj, map);
    
    // Serialize back to JSON string
    serde_json::to_string(&decompressed_obj).unwrap_or_else(|_| String::new())
}

fn tokenize(value: &Value) -> HashMap<String, usize> {
    let mut tokens = HashMap::new();
    
    fn process_value(value: &Value, tokens: &mut HashMap<String, usize>) {
        match value {
            Value::Object(map) => {
                // Count each key
                for (key, val) in map {
                    *tokens.entry(key.clone()).or_insert(0) += 1;
                    process_value(val, tokens);
                }
            }
            Value::Array(arr) => {
                for item in arr {
                    process_value(item, tokens);
                }
            }
            _ => {}
        }
    }
    
    process_value(value, &mut tokens);
    tokens
}

fn replace_keys_with_tokens(obj: Value, tokens: &HashMap<String, usize>) -> (Value, Value) {
    // Sort tokens by frequency to assign most common keys to shortest tokens
    let mut token_vec: Vec<_> = tokens.iter().collect();
    token_vec.sort_by(|a, b| b.1.cmp(a.1));
    
    // Create token mapping
    let mut token_map = Map::new();
    let mut key_to_token = HashMap::new();
    
    // Assign single letters as tokens (a-z)
    for (i, (key, _)) in token_vec.iter().enumerate() {
        if i >= 26 { break; } // Only use a-z
        let token = ((i as u8) + b'a') as char;
        let token_str = token.to_string();
        
        token_map.insert(token_str.clone(), Value::String(key.to_string()));
        key_to_token.insert(key.to_string(), token_str);
    }
    
    // Replace all keys with their tokens
    fn replace_keys(value: Value, key_to_token: &HashMap<String, String>) -> Value {
        match value {
            Value::Object(map) => {
                let mut new_map = Map::new();
                for (key, val) in map {
                    let new_key = key_to_token.get(&key).cloned().unwrap_or(key);
                    new_map.insert(new_key, replace_keys(val, key_to_token));
                }
                Value::Object(new_map)
            }
            Value::Array(arr) => {
                let new_arr = arr.into_iter()
                    .map(|v| replace_keys(v, key_to_token))
                    .collect();
                Value::Array(new_arr)
            }
            _ => value,
        }
    }
    
    let tokenized_obj = replace_keys(obj, &key_to_token);
    (tokenized_obj, Value::Object(token_map))
}

fn replace_tokens_with_keys(obj: Value, token_map: &Value) -> Value {
    // Build reverse mapping from token to key
    let mut token_to_key = HashMap::new();
    
    if let Value::Object(map) = token_map {
        for (token, key) in map {
            if let Value::String(key_str) = key {
                token_to_key.insert(token.clone(), key_str.clone());
            }
        }
    }
    
    // Replace all tokens with their original keys
    fn replace_tokens(value: Value, token_to_key: &HashMap<String, String>) -> Value {
        match value {
            Value::Object(map) => {
                let mut new_map = Map::new();
                for (token, val) in map {
                    let original_key = token_to_key.get(&token).cloned().unwrap_or(token);
                    new_map.insert(original_key, replace_tokens(val, token_to_key));
                }
                Value::Object(new_map)
            }
            Value::Array(arr) => {
                let new_arr = arr.into_iter()
                    .map(|v| replace_tokens(v, token_to_key))
                    .collect();
                Value::Array(new_arr)
            }
            _ => value,
        }
    }
    
    replace_tokens(obj, &token_to_key)
} 