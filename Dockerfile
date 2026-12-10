FROM rust:1-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY browser ./browser
COPY skills ./skills
COPY data/sermons.zip ./data/sermons.zip
RUN cargo build --release --bin message-search --bin migrate-annotations

FROM debian:bookworm-slim
RUN useradd --system --home-dir /var/lib/message-search --create-home message-search
COPY --from=build /src/target/release/message-search /usr/local/bin/message-search
COPY --from=build /src/target/release/migrate-annotations /usr/local/bin/migrate-annotations
ENV MESSAGE_SEARCH_DATA_DIR=/var/lib/message-search
EXPOSE 8987
USER message-search
VOLUME ["/var/lib/message-search"]
ENTRYPOINT ["message-search", "--host", "0.0.0.0", "--port", "8987"]
