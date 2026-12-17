//! Compiles the gRPC schema with `protox`, so building needs no `protoc` on the machine.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let schema = "proto/demand/agent/v1/agent.proto";
    println!("cargo:rerun-if-changed={schema}");
    let descriptors = protox::compile([schema], ["proto"])?;
    // The agent and the gateway bring their own TLS transport; the generated `connect` would also clash
    // with the `Connect` call.
    tonic_prost_build::configure().build_transport(false).compile_fds(descriptors)?;
    Ok(())
}
