use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct SlowApi {
    #[env("SLOW_API_URL", default = "https://laravelslowapi-main-j3y6l3.laravel.cloud/api")]
    pub url: String,
}

#[derive(Debug, Clone, Section)]
pub struct BadVersionApi {
    #[env(
        "BAD_VERSION_API_URL",
        default = "https://laravelslowapi-main-j3y6l3.laravel.cloud/api"
    )]
    pub url: String,
}
