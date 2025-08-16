FROM rust:1.88

# Installs clippy and llvm18 onto a new image

RUN apt-get update && \
    apt-get install -y wget gnupg lsb-release software-properties-common && \
    apt-get install -y \
        libzstd-dev libz3-dev && \
    apt-get clean && rm -rf /var/lib/apt/lists/* \
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y 

RUN wget https://apt.llvm.org/llvm.sh && \
    chmod +x llvm.sh && \
    ./llvm.sh 18 all && \
    rm llvm.sh
RUN rustup component add clippy
RUN rustup component add rustfmt

WORKDIR /workspace