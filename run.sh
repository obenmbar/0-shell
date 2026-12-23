#!/bin/bash
set -e

cargo build --workspace
./target/debug/shell
