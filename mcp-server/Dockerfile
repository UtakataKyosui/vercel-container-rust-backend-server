FROM golang:1.25-trixie AS build
WORKDIR /src
COPY go.mod go.sum ./
RUN go mod download
COPY *.go ./
RUN CGO_ENABLED=0 go build -trimpath -ldflags="-s -w" -o /mcp-server .

FROM gcr.io/distroless/static-debian13:nonroot
COPY --from=build /mcp-server /mcp-server
ENV PORT=80
EXPOSE 80
ENTRYPOINT ["/mcp-server"]
