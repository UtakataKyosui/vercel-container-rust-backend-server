// Command mcp-server exposes one user's tasks and items to MCP clients over stdio.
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

const instructions = `Tasks and items (belongings/supplies) of a single user of the task app.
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
	email := os.Getenv("MCP_USER_EMAIL")
	if databaseURL == "" || email == "" {
		return errors.New("DATABASE_URL and MCP_USER_EMAIL must be set")
	}

	db, err := pgxpool.New(ctx, databaseURL)
	if err != nil {
		return fmt.Errorf("connect to database: %w", err)
	}
	defer db.Close()

	a := &app{db: db}
	err = db.QueryRow(ctx, "SELECT id FROM users WHERE email = $1", email).Scan(&a.userID)
	if errors.Is(err, pgx.ErrNoRows) {
		return fmt.Errorf("no user with email %q (MCP_USER_EMAIL)", email)
	}
	if err != nil {
		return fmt.Errorf("look up user: %w", err)
	}

	server := mcp.NewServer(
		&mcp.Implementation{Name: "task-items", Version: "v0.1.0"},
		&mcp.ServerOptions{Instructions: instructions},
	)
	a.registerTaskTools(server)
	a.registerItemTools(server)

	return server.Run(ctx, &mcp.StdioTransport{})
}

var no, yes = false, true

var (
	readOnly    = &mcp.ToolAnnotations{ReadOnlyHint: true, OpenWorldHint: &no}
	additive    = &mcp.ToolAnnotations{DestructiveHint: &no, OpenWorldHint: &no}
	modifying   = &mcp.ToolAnnotations{IdempotentHint: true, OpenWorldHint: &no}
	destructive = &mcp.ToolAnnotations{DestructiveHint: &yes, IdempotentHint: true, OpenWorldHint: &no}
)
