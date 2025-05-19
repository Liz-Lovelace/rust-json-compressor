use crate::tree_structs::Node;
use crate::jsn_parsing::{JsnSerialize, from_jsn};

pub fn serialize(root: &Node) -> String {
    root.to_jsn()
}

pub fn deserialize(jsn: &str) -> Result<Box<Node>, String> {
    from_jsn(jsn)
}
