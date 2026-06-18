FROM rust:1.96-bookworm AS lab

WORKDIR /workspace

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY examples ./examples
COPY tests ./tests
COPY data ./data
COPY docs ./docs
COPY README.md LICENSE ./

RUN cargo build --locked --example memory_lab

VOLUME ["/memory", "/reports"]

ENTRYPOINT ["./target/debug/examples/memory_lab"]
CMD ["benchmark", "--input", "data/sample_memory.csv", "--queries", "data/sample_queries.json", "--memory", "/memory", "--reports", "/reports"]
