FROM --platform=linux/amd64 ubuntu:22.04 AS tools
WORKDIR /work
COPY scripts/setup-linux.sh scripts/
RUN scripts/setup-linux.sh
COPY scripts/setup-vulkan.sh scripts/
RUN scripts/setup-vulkan.sh /vulkan
ENV VULKAN_SDK=/vulkan PATH=/root/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
COPY rust-toolchain.toml .
RUN curl -fsSL --proto '=https' https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none \
  && rustup toolchain install

FROM tools AS build
COPY . .
RUN cargo build --release --locked

FROM scratch
COPY --from=build /work/target/release/said-so /
