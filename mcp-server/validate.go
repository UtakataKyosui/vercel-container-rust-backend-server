package main

import (
	"errors"
	"fmt"
	"slices"
	"strings"
	"time"
	"unicode/utf8"
)

const (
	maxTitleLength       = 255
	maxNameLength        = 255
	maxDescriptionLength = 2000
	maxCategoryLength    = 100
	maxStock             = 1_000_000
)

// requiredText mirrors the web app's TrimStrings + required + max_length rules.
func requiredText(field, value string, max int) (string, error) {
	value = strings.TrimSpace(value)
	if value == "" {
		return "", fmt.Errorf("%s is required", field)
	}
	return value, maxLength(field, value, max)
}

// optionalText mirrors TrimStrings + ConvertEmptyStringsToNull: blank text is stored as NULL.
func optionalText(field string, value *string, max int) (*string, error) {
	if value == nil {
		return nil, nil
	}
	trimmed := strings.TrimSpace(*value)
	if trimmed == "" {
		return nil, nil
	}
	return &trimmed, maxLength(field, trimmed, max)
}

func maxLength(field, value string, max int) error {
	if utf8.RuneCountInString(value) > max {
		return fmt.Errorf("%s must be at most %d characters", field, max)
	}
	return nil
}

func validStock(stock *int32) error {
	if stock != nil && (*stock < 0 || *stock > maxStock) {
		return fmt.Errorf("stock must be between 0 and %d", maxStock)
	}
	return nil
}

func parseTime(field string, value *string) (*time.Time, error) {
	if value == nil || strings.TrimSpace(*value) == "" {
		return nil, nil
	}
	t, err := time.Parse(time.RFC3339, strings.TrimSpace(*value))
	if err != nil {
		return nil, fmt.Errorf("%s must be an RFC 3339 date-time with a UTC offset, e.g. 2026-12-10T09:00:00+09:00", field)
	}
	utc := t.UTC()
	return &utc, nil
}

func validSchedule(startsAt, endsAt *time.Time) error {
	if (startsAt == nil) != (endsAt == nil) {
		return errors.New("starts_at and ends_at must be set together")
	}
	if startsAt != nil && !endsAt.After(*startsAt) {
		return errors.New("ends_at must be after starts_at")
	}
	return nil
}

// normalizeCategory mirrors Item::parse_categories plus normalized_category in the web app.
func normalizeCategory(category string) *string {
	var categories []string
	for _, name := range strings.FieldsFunc(category, func(r rune) bool {
		return r == ',' || r == '、' || r == '，'
	}) {
		name = strings.TrimSpace(name)
		if name != "" && !slices.Contains(categories, name) {
			categories = append(categories, name)
		}
	}
	if len(categories) == 0 {
		return nil
	}
	joined := strings.Join(categories, ",")
	return &joined
}
