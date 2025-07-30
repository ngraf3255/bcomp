FROM rust:1.88

# Installs clippy and llvm18 onto a new image

RUN apt-get update && \
    apt-get install -y wget gnupg lsb-release software-properties-common && \
    bash -c "$(wget -O - https://apt.llvm.org/llvm.sh && chmod +x llvm.sh && ./llvm.sh 18)" && \
    apt-get install -y \
        libzstd-dev libz3-dev && \
    apt-get clean && rm -rf /var/lib/apt/lists/* \
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y 

ENV LLVM_CONFIG=/usr/bin/llvm-config-18
RUN rustup component add clippy
RUN rustup component add rustfmt

WORKDIR /workspace