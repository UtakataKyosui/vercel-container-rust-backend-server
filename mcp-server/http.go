package main

import (
	"context"
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"fmt"
	"log"
	"net/http"
	"os/signal"
	"strconv"
	"syscall"
	"time"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
	"github.com/modelcontextprotocol/go-sdk/auth"
	"github.com/modelcontextprotocol/go-sdk/mcp"
)

// serveHTTP serves stateless streamable HTTP at /mcp. Each request gets its own
// server bound to the user that owns the bearer token.
func serveHTTP(ctx context.Context, db *pgxpool.Pool, port string) error {
	srv := &http.Server{
		Addr:              ":" + port,
		Handler:           newHTTPHandler(db),
		ReadHeaderTimeout: 10 * time.Second,
	}

	ctx, stop := signal.NotifyContext(ctx, syscall.SIGINT, syscall.SIGTERM)
	defer stop()
	go func() {
		<-ctx.Done()
		shutdown, cancel := context.WithTimeout(context.Background(), 10*time.Second)
		defer cancel()
		srv.Shutdown(shutdown)
	}()

	log.Printf("serving MCP on :%s/mcp", port)
	if err := srv.ListenAndServe(); !errors.Is(err, http.ErrServerClosed) {
		return err
	}
	return nil
}

func newHTTPHandler(db *pgxpool.Pool) http.Handler {
	mcpHandler := mcp.NewStreamableHTTPHandler(func(r *http.Request) *mcp.Server {
		info := auth.TokenInfoFromContext(r.Context())
		if info == nil {
			return nil
		}
		userID, err := strconv.ParseInt(info.UserID, 10, 64)
		if err != nil {
			return nil
		}
		return (&app{db: db, userID: userID}).server()
	}, &mcp.StreamableHTTPOptions{Stateless: true, JSONResponse: true})

	requireToken := auth.RequireBearerToken(tokenVerifier(db), &auth.RequireBearerTokenOptions{
		AllowMissingExpiration: true,
	})

	mux := http.NewServeMux()
	mux.Handle("/mcp", requireToken(mcpHandler))
	return mux
}

// tokenVerifier resolves tokens issued on the web app's MCP token page.
func tokenVerifier(db *pgxpool.Pool) auth.TokenVerifier {
	return func(ctx context.Context, token string, _ *http.Request) (*auth.TokenInfo, error) {
		var userID int64
		err := db.QueryRow(ctx,
			`UPDATE mcp_tokens SET last_used_at = now() AT TIME ZONE 'UTC'
			 WHERE token_hash = $1
			 RETURNING user_id`,
			hashToken(token)).Scan(&userID)
		if errors.Is(err, pgx.ErrNoRows) {
			return nil, auth.ErrInvalidToken
		}
		if err != nil {
			return nil, fmt.Errorf("look up token: %w", err)
		}
		return &auth.TokenInfo{UserID: strconv.FormatInt(userID, 10)}, nil
	}
}

// hashToken must match McpToken::hash in src/models/mcp_token.rs.
func hashToken(token string) string {
	sum := sha256.Sum256([]byte(token))
	return hex.EncodeToString(sum[:])
}
