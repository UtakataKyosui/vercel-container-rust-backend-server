package main

import (
	"strings"
	"testing"
	"time"
)

func TestNormalizeCategory(t *testing.T) {
	tests := []struct {
		in   string
		want string
	}{
		{"食品", "食品"},
		{" 食品 , 日用品 ", "食品,日用品"},
		{"食品、日用品，文具", "食品,日用品,文具"},
		{"食品,食品、 食品 ,日用品", "食品,日用品"},
		{"b,a,b", "b,a"},
		{"a,,b", "a,b"},
	}
	for _, tt := range tests {
		got := normalizeCategory(tt.in)
		if got == nil || *got != tt.want {
			t.Errorf("normalizeCategory(%q) = %v, want %q", tt.in, got, tt.want)
		}
	}

	for _, in := range []string{"", "  ", ",", " 、，, "} {
		if got := normalizeCategory(in); got != nil {
			t.Errorf("normalizeCategory(%q) = %q, want nil", in, *got)
		}
	}
}

func TestCategoryInputChecksLengthBeforeNormalizing(t *testing.T) {
	// 101 characters that normalize to a single short category still fail, as in the web form.
	raw := "a" + strings.Repeat(",", 100)
	if _, err := categoryInput(&raw); err == nil {
		t.Error("expected a 101-character category to be rejected")
	}

	ok := strings.Repeat("あ", 100)
	if got, err := categoryInput(&ok); err != nil || got == nil || *got != ok {
		t.Errorf("categoryInput(100 chars) = %v, %v", got, err)
	}
}

func TestRequiredText(t *testing.T) {
	if _, err := requiredText("title", "   ", maxTitleLength); err == nil {
		t.Error("blank title should be rejected")
	}
	if got, err := requiredText("title", "  買い物  ", maxTitleLength); err != nil || got != "買い物" {
		t.Errorf("requiredText trimmed = %q, %v", got, err)
	}
	if _, err := requiredText("title", strings.Repeat("あ", 255), maxTitleLength); err != nil {
		t.Errorf("255 multibyte characters should pass: %v", err)
	}
	if _, err := requiredText("title", strings.Repeat("あ", 256), maxTitleLength); err == nil {
		t.Error("256 characters should be rejected")
	}
}

func TestOptionalText(t *testing.T) {
	blank := "  "
	if got, err := optionalText("description", &blank, maxDescriptionLength); got != nil || err != nil {
		t.Errorf("blank description = %v, %v; want nil, nil", got, err)
	}
	long := strings.Repeat("x", maxDescriptionLength+1)
	if _, err := optionalText("description", &long, maxDescriptionLength); err == nil {
		t.Error("2001 characters should be rejected")
	}
}

func TestValidStock(t *testing.T) {
	for _, n := range []int32{0, 1, maxStock} {
		if err := validStock(&n); err != nil {
			t.Errorf("stock %d: %v", n, err)
		}
	}
	for _, n := range []int32{-1, maxStock + 1} {
		if err := validStock(&n); err == nil {
			t.Errorf("stock %d should be rejected", n)
		}
	}
	if err := validStock(nil); err != nil {
		t.Errorf("nil stock: %v", err)
	}
}

func TestSchedule(t *testing.T) {
	start := "2026-12-10T09:00:00+09:00"
	end := "2026-12-10T10:00:00+09:00"

	startsAt, endsAt, err := parseSchedule(&start, &end)
	if err != nil {
		t.Fatal(err)
	}
	if want := time.Date(2026, 12, 10, 0, 0, 0, 0, time.UTC); !startsAt.Equal(want) || startsAt.Location() != time.UTC {
		t.Errorf("starts_at = %v, want %v in UTC", startsAt, want)
	}
	if err := validSchedule(startsAt, endsAt); err != nil {
		t.Errorf("valid schedule rejected: %v", err)
	}
	if err := validSchedule(endsAt, startsAt); err == nil {
		t.Error("ends_at before starts_at should be rejected")
	}
	if err := validSchedule(startsAt, startsAt); err == nil {
		t.Error("ends_at equal to starts_at should be rejected")
	}
	if err := validSchedule(startsAt, nil); err == nil {
		t.Error("starts_at without ends_at should be rejected")
	}
	if err := validSchedule(nil, nil); err != nil {
		t.Errorf("unscheduled task rejected: %v", err)
	}

	bad := "2026-12-10 09:00"
	if _, _, err := parseSchedule(&bad, &end); err == nil {
		t.Error("non-RFC 3339 time should be rejected")
	}
}
