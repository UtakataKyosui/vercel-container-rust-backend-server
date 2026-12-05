//! Input rules shared by the tools, matching the web app's forms.

use laravel::time::Timestamp;

use super::ToolError;
use crate::models::Item;

pub const MAX_TITLE: usize = 255;
pub const MAX_NAME: usize = 255;
pub const MAX_DESCRIPTION: usize = 2000;
pub const MAX_CATEGORY: usize = 100;
pub const MAX_STOCK: i32 = 1_000_000;

pub fn required_text(field: &str, value: &str, max: usize) -> Result<String, ToolError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(format!("{field} is required"));
    }
    max_length(field, value, max)?;
    Ok(value.to_owned())
}

/// Blank text is stored as NULL, like the web app's empty form fields.
pub fn optional_text(field: &str, value: Option<&str>, max: usize) -> Result<Option<String>, ToolError> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    max_length(field, value, max)?;
    Ok(Some(value.to_owned()))
}

/// Validates the raw input length, then stores the categories deduplicated and comma-joined.
pub fn category(value: Option<&str>) -> Result<Option<String>, ToolError> {
    let Some(value) = optional_text("category", value, MAX_CATEGORY)? else {
        return Ok(None);
    };
    let categories = Item::parse_categories(&value);
    Ok((!categories.is_empty()).then(|| categories.join(",")))
}

pub fn stock(value: Option<i32>) -> Result<Option<i32>, ToolError> {
    match value {
        Some(stock) if !(0..=MAX_STOCK).contains(&stock) => Err(format!("stock must be between 0 and {MAX_STOCK}")),
        _ => Ok(value),
    }
}

pub fn timestamp(field: &str, value: Option<&str>) -> Result<Option<Timestamp>, ToolError> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    value
        .parse()
        .map(Some)
        .map_err(|_| format!("{field} must be an RFC 3339 date-time with a UTC offset, e.g. 2026-12-10T09:00:00+09:00"))
}

pub fn schedule(starts_at: Option<Timestamp>, ends_at: Option<Timestamp>) -> Result<(), ToolError> {
    match (starts_at, ends_at) {
        (Some(start), Some(end)) if end <= start => Err("ends_at must be after starts_at".to_string()),
        (Some(_), None) | (None, Some(_)) => Err("starts_at and ends_at must be set together".to_string()),
        _ => Ok(()),
    }
}

fn max_length(field: &str, value: &str, max: usize) -> Result<(), ToolError> {
    if value.chars().count() > max {
        return Err(format!("{field} must be at most {max} characters"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_text_trims_and_limits_characters() {
        assert_eq!(required_text("title", "  買い物  ", 3).unwrap(), "買い物");
        assert!(required_text("title", "   ", 10).is_err());
        assert!(required_text("title", "買い物リスト", 3).is_err());
    }

    #[test]
    fn optional_text_turns_blank_into_none() {
        assert_eq!(optional_text("description", Some("  "), 10).unwrap(), None);
        assert_eq!(optional_text("description", None, 10).unwrap(), None);
        assert_eq!(
            optional_text("description", Some(" a "), 10).unwrap().as_deref(),
            Some("a")
        );
    }

    #[test]
    fn category_is_deduplicated_and_comma_joined() {
        assert_eq!(
            category(Some("文具、事務用品,文具，")).unwrap().as_deref(),
            Some("文具,事務用品")
        );
        assert_eq!(category(Some(" , 、")).unwrap(), None);
        assert!(category(Some(&"a".repeat(MAX_CATEGORY + 1))).is_err());
    }

    #[test]
    fn stock_must_be_in_range() {
        assert!(stock(Some(-1)).is_err());
        assert!(stock(Some(MAX_STOCK + 1)).is_err());
        assert_eq!(stock(Some(0)).unwrap(), Some(0));
        assert_eq!(stock(None).unwrap(), None);
    }

    #[test]
    fn timestamp_requires_an_offset_and_converts_to_utc() {
        let parsed = timestamp("starts_at", Some("2026-12-10T09:00:00+09:00"))
            .unwrap()
            .unwrap();
        assert_eq!(parsed.to_string(), "2026-12-10T00:00:00Z");
        assert!(timestamp("starts_at", Some("2026-12-10T09:00:00")).is_err());
        assert_eq!(timestamp("starts_at", Some(" ")).unwrap(), None);
    }

    #[test]
    fn schedule_needs_both_ends_in_order() {
        let start = timestamp("s", Some("2026-12-10T09:00:00Z")).unwrap();
        let end = timestamp("e", Some("2026-12-10T10:00:00Z")).unwrap();
        assert!(schedule(start, end).is_ok());
        assert!(schedule(end, start).is_err());
        assert!(schedule(start, start).is_err());
        assert!(schedule(start, None).is_err());
        assert!(schedule(None, None).is_ok());
    }
}
