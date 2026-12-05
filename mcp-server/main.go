// Command mcp-server exposes a user's tasks and items to MCP clients.
//
// With PORT set it serves streamable HTTP at /mcp and identifies the user by bearer
// token; otherwise it speaks stdio as the user named by MCP_USER_EMAIL.
package main

import (
	"context"
	"errors"
	"fmt"
	"log"
	"os"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
	"github.com/modelcontextprotocol/go-sdk/mcp"
)

const instructions = `Tasks and items (belongings/supplies) of one user of the task app.
All timestamps are UTC (RFC 3339). Writes go straight to the database, so Google Calendar
events and Google Drive sync are NOT updated by these tools.`

// app holds the resolved user; every query is scoped to userID.
type app struct {
	db     *pgxpool.Pool
	userID int64
}

func main() {
	// Stdout carries the protocol, so logs must go to stderr.
	log.SetOutput(os.Stderr)
	if err := run(context.Background()); err != nil {
		log.Fatal(err)
	}
}

func run(ctx context.Context) error {
	databaseURL := os.Getenv("DATABASE_URL")
	if databaseURL == "" {
		return errors.New("DATABASE_URL must be set")
	}

	db, err := pgxpool.New(ctx, databaseURL)
	if err != nil {
		return fmt.Errorf("connect to database: %w", err)
	}
	defer db.Close()

	if port := os.Getenv("PORT"); port != "" {
		return serveHTTP(ctx, db, port)
	}
	return serveStdio(ctx, db, os.Getenv("MCP_USER_EMAIL"))
}

func serveStdio(ctx context.Context, db *pgxpool.Pool, email string) error {
	if email == "" {
		return errors.New("MCP_USER_EMAIL must be set when PORT is not")
	}

	a := &app{db: db}
	err := db.QueryRow(ctx, "SELECT id FROM users WHERE email = $1", email).Scan(&a.userID)
	if errors.Is(err, pgx.ErrNoRows) {
		return fmt.Errorf("no user with email %q (MCP_USER_EMAIL)", email)
	}
	if err != nil {
		return fmt.Errorf("look up user: %w", err)
	}

	return a.server().Run(ctx, &mcp.StdioTransport{})
}

func (a *app) server() *mcp.Server {
	server := mcp.NewServer(
		&mcp.Implementation{Name: "task-items", Version: "v0.2.0"},
		&mcp.ServerOptions{Instructions: instructions},
	)
	a.registerTaskTools(server)
	a.registerItemTools(server)
	return server
}

var no, yes = false, true

var (
	readOnly    = &mcp.ToolAnnotations{ReadOnlyHint: true, OpenWorldHint: &no}
	additive    = &mcp.ToolAnnotations{DestructiveHint: &no, OpenWorldHint: &no}
	modifying   = &mcp.ToolAnnotations{IdempotentHint: true, OpenWorldHint: &no}
	destructive = &mcp.ToolAnnotations{DestructiveHint: &yes, IdempotentHint: true, OpenWorldHint: &no}
)
