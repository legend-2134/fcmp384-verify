FROM monero-linux-verify:bookworm

RUN apt-get update && apt-get install -y --no-install-recommends \
    golang-go \
    clang-format \
    python3-cryptography \
    && rm -rf /var/lib/apt/lists/*

ENV GOPATH=/usr/local/go-packages
ENV PATH="/usr/local/go-packages/bin:${PATH}"

RUN go install github.com/mmcloughlin/addchain/cmd/addchain@latest \
    && which addchain && addchain --help || true
