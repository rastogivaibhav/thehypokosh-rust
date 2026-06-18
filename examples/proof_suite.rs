use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let args = std::env::args().collect::<Vec<_>>();
    bench_support::run_proof_stack(&args[1..])
}

#[path = "bench_support/mod.rs"]
mod bench_support;
