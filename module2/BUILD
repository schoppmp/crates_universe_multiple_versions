load("@rules_rust//rust:defs.bzl", "rust_binary")

rust_binary(
    name = "run_hello",
    srcs = ["run_hello.rs"],
    deps = [
        "@crate_index//:hello-world-in-rust",
        "@module1//:hello_wrapper"
    ],
)