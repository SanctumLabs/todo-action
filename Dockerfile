FROM rust:1.96-alpine3.21 as builder

RUN apk add --no-cache musl-dev

WORKDIR /usr/src/todo-action

COPY --link . .

RUN cargo install --path .

FROM scratch

COPY --link --from=builder /usr/local/cargo/bin/todo-action /usr/local/bin/todo-action

ENTRYPOINT [ "/usr/local/bin/todo-action" ]
