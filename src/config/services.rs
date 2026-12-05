use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct ItemImages {
    #[env("ITEM_IMAGE_DISK", default = "public")]
    pub disk: String,
}
