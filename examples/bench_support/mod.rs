#![allow(dead_code)]

use std::error::Error;

pub fn run_memory_lab(args: &[String]) -> Result<(), Box<dyn Error>> {
    thehypokosh_core::run_memory_lab(args)
}

pub fn run_proof_stack(args: &[String]) -> Result<(), Box<dyn Error>> {
    thehypokosh_core::run_proof_stack(args)
}
