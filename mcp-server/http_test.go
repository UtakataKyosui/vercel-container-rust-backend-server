package main

import (
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
)

func TestHashTokenMatchesWebApp(t *testing.T) {
	// Same vector as token_hash_is_lowercase_sha256_hex in tests/mcp_tokens.rs.
	got := hashToken("abc")
	want := "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
	if got != want {
		t.Fatalf("hashToken(abc) = %s, want %s", got, want)
	}
}

func TestHTTPRequiresBearerToken(t *testing.T) {
	handler := newHTTPHandler(nil)
	req := httptest.NewRequest(http.MethodPost, "/mcp", strings.NewReader(`{}`))
	rec := httptest.NewRecorder()

	handler.ServeHTTP(rec, req)

	if rec.Code != http.StatusUnauthorized {
		t.Fatalf("status = %d, want %d", rec.Code, http.StatusUnauthorized)
	}
}
