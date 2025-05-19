use serde_json::Value;
use crate::compressor::{compress_object, decompress_jsn};
use colored::*;
use std::io::{Write};
use flate2::write::{GzEncoder, ZlibEncoder, DeflateEncoder};
use flate2::Compression;

struct GeneralPurposeCompressedResult {
    name: String,
    original_size: usize,
    compressed_size: usize,
}

impl GeneralPurposeCompressedResult {
    fn new(name: &str, original_size: usize, compressed_size: usize) -> Self {
        Self {
            name: name.to_string(),
            original_size,
            compressed_size,
        }
    }

    fn print(&self) {
        let compression_percentage = 100.0 - (self.compressed_size as f64 / self.original_size as f64) * 100.0;
        
        let compression_text = if compression_percentage >= 0.0 {
            format!("-{:.2}%", compression_percentage)
        } else {
            format!("+{:.2}%", -compression_percentage)
        };
        
        let compression_colored = if compression_percentage >= 0.0 {
            compression_text.green()
        } else {
            compression_text.red()
        };
        
        println!(
            "{:<10}{:<8}{:>4} -> {:<6}",
            format!("{}:", self.name).dimmed(),
            compression_colored,
            self.original_size,
            self.compressed_size
        );
    }
}

fn compress_with_algorithm(data: &[u8], algorithm: &str) -> Vec<u8> {
    let mut result = Vec::new();
    match algorithm {
        "gzip" => {
            let mut encoder = GzEncoder::new(result, Compression::best());
            encoder.write_all(data).unwrap();
            result = encoder.finish().unwrap();
        },
        "zlib" => {
            let mut encoder = ZlibEncoder::new(result, Compression::best());
            encoder.write_all(data).unwrap();
            result = encoder.finish().unwrap();
        },
        "deflate" => {
            let mut encoder = DeflateEncoder::new(result, Compression::best());
            encoder.write_all(data).unwrap();
            result = encoder.finish().unwrap();
        },
        _ => result = data.to_vec(),
    }
    result
}

fn normalize_json(json_string: &str) -> Result<String, serde_json::Error> {
    // Parse the JSON string
    let value: Value = serde_json::from_str(json_string)?;
    
    // Re-serialize it to remove whitespace and normalize
    Ok(serde_json::to_string(&value)?)
}

pub fn test_json_string(json_string: &str, source_name: &str) {
    // Normalize the JSON string
    let normalized_json = match normalize_json(json_string) {
        Ok(normalized) => normalized,
        Err(e) => {
            println!("{} Invalid JSON in {}: {}", "ERROR:".red(), source_name, e);
            return;
        }
    };
    
    // Calculate original size
    let original_size = normalized_json.len();
    
    // Deserialize the content
    let json_obj: Value = serde_json::from_str(&normalized_json).unwrap(); 
    
    // Compress the object into an arbitrary string format
    let compressed = compress_object(json_obj.clone());
    let compressed_size = compressed.len();
    
    // Decompress back to a JSON string
    let decompressed_json_str = decompress_jsn(&compressed);
    
    // Deserialize the decompressed JSON string for validation
    let decompressed_obj: Value = match serde_json::from_str(&decompressed_json_str) {
        Ok(obj) => obj,
        Err(e) => {
            println!("Error deserializing decompressed JSON: {}", e);
            return;
        }
    };
    
    // Validate that the decompressed object matches the original
    let is_equal = json_obj == decompressed_obj;
    
    // Print validation status
    let validation_status = if is_equal { "success".green() } else { "failure".red() };
    println!("{} {}", validation_status, source_name);
    
    // Base compression (our custom method)
    let base_result = GeneralPurposeCompressedResult::new("base", original_size, compressed_size);
    
    // Apply standard compression algorithms to both original and our compressed data
    let compression_algorithms = vec!["gzip", "zlib", "deflate"];
    
    let mut results_line = format!("{:<10}{:<8}{:>4} -> {:<6}", 
        format!("{}:", base_result.name).dimmed(),
        if (100.0 - (base_result.compressed_size as f64 / base_result.original_size as f64) * 100.0) >= 0.0 {
            format!("-{:.2}%", 100.0 - (base_result.compressed_size as f64 / base_result.original_size as f64) * 100.0).green()
        } else {
            format!("+{:.2}%", -(100.0 - (base_result.compressed_size as f64 / base_result.original_size as f64) * 100.0)).red()
        },
        base_result.original_size,
        base_result.compressed_size
    );
    
    for algorithm in &compression_algorithms {
        // Original JSON with standard compression
        let compressed_original = compress_with_algorithm(normalized_json.as_bytes(), algorithm);
        let original_compressed_size = compressed_original.len();
        
        // Our compressed data with standard compression
        let compressed_ours = compress_with_algorithm(compressed.as_bytes(), algorithm);
        let ours_compressed_size = compressed_ours.len();
        
        // Calculate delta between compressing raw JSON vs compressing our compressed JSON
        let delta = ours_compressed_size as isize - original_compressed_size as isize;
        let delta_percentage = (delta as f64 / original_compressed_size as f64) * 100.0;
        
        let delta_text = if delta <= 0 {
            format!("-{:.2}%", delta_percentage)
        } else {
            format!("+{:.2}%", delta_percentage)
        };
        
        let delta_colored = if delta <= 0 {
            delta_text.green()
        } else {
            delta_text.red()
        };
        
        results_line.push_str(&format!("  {:<10}{:<8}{:>4} -> {:<6}",
            format!("{}:", algorithm).dimmed(),
            delta_colored,
            original_compressed_size,
            ours_compressed_size
        ));
    }
    
    println!("{}", results_line);
    
    // Print error details if validation failed
    if !is_equal {
        println!("{}", "ERROR: Decompressed data doesn't match original!".red());
        println!("Original: {}", serde_json::to_string_pretty(&json_obj).unwrap());
        println!("Decompressed: {}", serde_json::to_string_pretty(&decompressed_obj).unwrap());
    }
    
    println!("----------------------------");
}