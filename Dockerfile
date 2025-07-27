FROM rust:1.88

RUN apt-get update && \
    apt-get install -y wget gnupg lsb-release software-properties-common && \
    bash -c "$(wget -O - https://apt.llvm.org/llvm.sh)" && \
    apt-get install -y \
        llvm-19 clang-19 lld-19 llvm-19-dev && \
    apt-get clean && rm -rf /var/lib/apt/lists/*

WORKDIR /workspace