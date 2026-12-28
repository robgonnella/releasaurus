ARG RELEASAURUS_VERSION
################################################################################
# Build
################################################################################
FROM rust:1.94.1-alpine3.23 AS builder
ARG RELEASAURUS_VERSION
RUN apk add --update --no-cache curl \
  && curl -L --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh | sh \
  && cargo binstall releasaurus@$RELEASAURUS_VERSION \
  && releasaurus --version

################################################################################
# Final Alpine
################################################################################
FROM alpine:3.24 AS alpine
RUN apk add --update --no-cache git
COPY --from=builder /usr/local/cargo/bin/releasaurus /usr/local/bin
ENTRYPOINT [ "releasaurus" ]

################################################################################
# Final Distroless
################################################################################
FROM gcr.io/distroless/static-debian13 AS distroless
COPY --from=builder /usr/local/cargo/bin/releasaurus /releasaurus
ENTRYPOINT [ "/releasaurus" ]
