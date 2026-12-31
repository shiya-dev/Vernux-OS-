# syntax=docker/dockerfile:1
FROM rust:1.85-bookworm AS build
WORKDIR /src
COPY core/Cargo.toml core/Cargo.toml
COPY core/src core/src
WORKDIR /src/core
RUN cargo build --release

FROM debian:bookworm-slim
RUN groupadd --system --gid 10001 vernux \
 && useradd --system --uid 10001 --gid 10001 --home-dir /nonexistent \
      --shell /usr/sbin/nologin vernux
COPY --from=build /src/core/target/release/vernux-core /usr/local/bin/vernux-core
USER 10001:10001
EXPOSE 8787
ENTRYPOINT ["/usr/local/bin/vernux-core"]
