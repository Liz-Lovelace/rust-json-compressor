use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
enum Jsn {
    List(Vec<Jsn>),
    Str(String),
    CallFunc(usize, Vec<u8>), // index into definitions, and the string bytes
}

#[derive(Debug, Clone)]
enum Definition {
    KnownLengthStringDefinition(u8), // length
}

// JSON Value -> Jsn
fn value_to_jsn(value: &Value) -> Jsn {
    match value {
        Value::Array(arr) => Jsn::List(arr.iter().map(value_to_jsn).collect()),
        Value::String(s) => Jsn::Str(s.clone()),
        _ => panic!("Only arrays and strings are supported!"),
    }
}

// Jsn -> JSON Value
fn jsn_to_value(jsn: &Jsn) -> Value {
    match jsn {
        Jsn::List(arr) => Value::Array(arr.iter().map(jsn_to_value).collect()),
        Jsn::Str(s) => Value::String(s.clone()),
        Jsn::CallFunc(_, bytes) => {
            // CallFunc is always a string, bytes are the string content
            Value::String(String::from_utf8(bytes.clone()).expect("Invalid UTF-8 in CallFunc"))
        }
    }
}

// Collect all string lengths in the tree
fn collect_string_lengths(jsn: &Jsn, lengths: &mut HashMap<u8, Vec<String>>) {
    match jsn {
        Jsn::List(children) => {
            for child in children {
                collect_string_lengths(child, lengths);
            }
        }
        Jsn::Str(s) => {
            lengths.entry(s.len() as u8).or_default().push(s.clone());
        }
        Jsn::CallFunc(_, _) => {}
    }
}

// Replace strings of known length with CallFunc
fn rewrite_with_callfuncs(
    jsn: &Jsn,
    length_to_def_index: &HashMap<u8, usize>,
) -> Jsn {
    match jsn {
        Jsn::List(children) => {
            Jsn::List(children.iter().map(|c| rewrite_with_callfuncs(c, length_to_def_index)).collect())
        }
        Jsn::Str(s) => {
            if let Some(&def_index) = length_to_def_index.get(&(s.len() as u8)) {
                Jsn::CallFunc(def_index, s.as_bytes().to_vec())
            } else {
                Jsn::Str(s.clone())
            }
        }
        Jsn::CallFunc(_, _) => jsn.clone(),
    }
}

// Encode definitions and jsn tree
fn encode_with_definitions(jsn: &Jsn, definitions: &[Definition], out: &mut Vec<u8>) {
    // Write number of definitions
    out.push(definitions.len() as u8);
    // Write definitions
    for def in definitions {
        match def {
            Definition::KnownLengthStringDefinition(len) => {
                out.push(0);
                out.push(*len);
            }
        }
    }
    // Write the jsn tree
    encode_jsn_with_defs(jsn, out);
}

// Encode jsn tree with CallFunc support
fn encode_jsn_with_defs(jsn: &Jsn, out: &mut Vec<u8>) {
    match jsn {
        Jsn::List(arr) => {
            out.push(0);
            out.push(arr.len() as u8);
            for child in arr {
                encode_jsn_with_defs(child, out);
            }
        }
        Jsn::Str(s) => {
            out.push(1);
            out.push(s.len() as u8);
            out.extend_from_slice(s.as_bytes());
        }
        Jsn::CallFunc(def_index, bytes) => {
            out.push((*def_index as u8) | 0b1000_0000);
            out.extend_from_slice(bytes);
        }
    }
}

// Decode definitions and jsn tree
fn decode_with_definitions(buf: &[u8]) -> (Jsn, usize) {
    let num_defs = buf[0] as usize;
    let mut definitions = Vec::new();
    let mut offset = 1;
    for _ in 0..num_defs {
        match buf[offset] {
            0 => {
                let len = buf[offset + 1];
                definitions.push(Definition::KnownLengthStringDefinition(len));
                offset += 2;
            }
            _ => panic!("Unknown definition type"),
        }
    }
    let (jsn, consumed) = decode_jsn_with_defs(&buf[offset..], &definitions);
    (jsn, offset + consumed)
}

// Decode jsn tree with CallFunc support
fn decode_jsn_with_defs(buf: &[u8], definitions: &[Definition]) -> (Jsn, usize) {
    if buf.is_empty() {
        panic!("Unexpected end of buffer");
    }
    let tag = buf[0];
    if tag & 0b1000_0000 != 0 {
        // CallFunc
        let def_index = (tag & 0b0111_1111) as usize;
        match definitions[def_index] {
            Definition::KnownLengthStringDefinition(len) => {
                let start = 1;
                let end = 1 + len as usize;
                let bytes = buf[start..end].to_vec();
                (Jsn::CallFunc(def_index, bytes), end)
            }
        }
    } else {
        match tag {
            0 => {
                let len = buf[1] as usize;
                let mut arr = Vec::with_capacity(len);
                let mut offset = 2;
                for _ in 0..len {
                    let (child, consumed) = decode_jsn_with_defs(&buf[offset..], definitions);
                    arr.push(child);
                    offset += consumed;
                }
                (Jsn::List(arr), offset)
            }
            1 => {
                let len = buf[1] as usize;
                let s = String::from_utf8(buf[2..2+len].to_vec()).unwrap();
                (Jsn::Str(s), 2 + len)
            }
            _ => panic!("Unknown tag"),
        }
    }
}

// Public API

pub fn compress_json(json: &str) -> Vec<u8> {
    let value: Value = serde_json::from_str(json).expect("Invalid JSON");
    let jsn = value_to_jsn(&value);

    // 1. Collect string lengths
    let mut lengths: HashMap<u8, Vec<String>> = HashMap::new();
    collect_string_lengths(&jsn, &mut lengths);

    // 2. Build definitions and mapping
    let mut definitions = Vec::new();
    let mut length_to_def_index = HashMap::new();
    for (&len, strings) in &lengths {
        if strings.len() > 2 {
            let idx = definitions.len();
            definitions.push(Definition::KnownLengthStringDefinition(len));
            length_to_def_index.insert(len, idx);
        }
    }

    // 3. Rewrite jsn with CallFuncs
    let jsn = rewrite_with_callfuncs(&jsn, &length_to_def_index);

    // 4. Encode
    let mut out = Vec::new();
    encode_with_definitions(&jsn, &definitions, &mut out);
    out
}

pub fn decompress_jsn(buffer: &[u8]) -> String {
    let (jsn, _consumed) = decode_with_definitions(buffer);
    let value = jsn_to_value(&jsn);
    serde_json::to_string(&value).unwrap()
} 