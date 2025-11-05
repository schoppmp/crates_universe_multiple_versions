load("@rules_rust//rust:defs.bzl", "rust_library")

rust_library(
    name = "hello_wrapper",
    srcs = ["hello_wrapper.rs"],
    deps = ["@crate_index//:hello-world-in-rust"],
    visibility = ["//visibility:public"]
)