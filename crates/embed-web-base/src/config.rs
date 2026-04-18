use std::{
    path::{Path, PathBuf},
    sync::OnceLock,
};

use serde::de::DeserializeOwned;
use snafu::{IntoError, Location, ResultExt, Snafu};
use tracing as log;

static CONFIG_DIR: OnceLock<ConfigDir> = OnceLock::new();

/// Associates a configuration type with a TOML file on disk.
///
/// `FILE_NAME` is resolved relative to the configuration directory set via [`set_path`].
///
/// # Example
/// ```rust
/// struct AppConfig { ... }
///
/// impl ConfigFile for AppConfig {
///     const FILE_NAME: &'static str = "app.toml"; // resolves to <config_dir>/app.toml
/// }
/// ```
pub trait ConfigFile {
    const FILE_NAME: &'static str;

    fn path() -> PathBuf {
        let path = CONFIG_DIR.get().unwrap().path.join(Self::FILE_NAME);

        if path.exists() {
            std::fs::canonicalize(path).unwrap()
        } else {
            path
        }
    }
}

/// A type that can be deserialized from a TOML configuration file.
///
/// Provides an optional mechanism to generate a default placeholder file
/// when no configuration exists on disk. Types that implement [`Default`]
/// and [`Serialize`] receive this automatically via a blanket impl.
pub trait Configuration: DeserializeOwned {
    fn generate_placeholder() -> Option<toml::Value>
    where
        Self: Sized,
    {
        None
    }
}
impl<T> Configuration for T
where
    T: Default + serde::Serialize + for<'de> serde::Deserialize<'de>,
{
    fn generate_placeholder() -> Option<toml::Value>
    where
        Self: Sized,
    {
        Some(
            toml::Value::try_from(T::default())
                .expect("failed to generate default placeholder toml!"),
        )
    }
}

#[derive(Snafu)]
#[my_error::stack_trace_debug]
pub enum Error {
    #[snafu(display("error in the configuration file, reason: {reason}"))]
    ConfigEntry {
        #[snafu(implicit)]
        location: Location,
        reason: String,
    },
    ConfigFile {
        #[snafu(implicit)]
        location: Location,
        #[snafu(source)]
        reason: std::io::Error,
    },
    #[snafu(
        display(
            "system filesystem error while reading '{}'",
            path.to_string_lossy()
        )
    )]
    FileSystem {
        #[snafu(implicit)]
        location: Location,
        #[snafu(source)]
        error: std::io::Error,
        path: PathBuf,
    },
}

#[derive(Debug)]
struct ConfigDir {
    path: PathBuf,
}

/// Sets the configuration directory relative to the application binary.
///
/// Has no effect if called more than once — the path is initialized only on
/// the first call and subsequent calls are silently ignored.
///
/// # Arguments
/// * `path` — path relative to the application binary's directory.
///
/// # Example
/// ```rust
/// config::set_path("conf");  // resolves to <binary_dir>/conf
/// ```
pub fn set_path(path: impl AsRef<Path>) {
    let path = crate::app_dir().join(path.as_ref());
    CONFIG_DIR.get_or_init(|| ConfigDir { path });
}

/// Loads a configuration file, creating a default placeholder if it does not exist.
///
/// The configuration directory is set via [`set_path`]. If no path has been set,
/// the binary's directory is used as a fallback.
///
/// # Type Parameters
/// * `T` — the configuration type to deserialize into. Must implement [`Configuration`]
///   (for placeholder generation) and [`ConfigFile`] (for the filename via `FILE_NAME`).
///
/// # Errors
/// * [`Error::ConfigEntry`] — the file exists but contains invalid TOML.
/// * [`Error::FileSystem`] — a filesystem operation failed (create dir, write, or read).
///
/// # Panics
/// * If the loaded path cannot be canonicalized.
///
/// # Exits
/// Calls [`std::process::exit`] if:
/// * No placeholder can be generated and the config file is missing.
/// * The config path exists but is not a file.
/// * The config file does not have a `.toml` extension.
pub fn load<T>() -> Result<T, Error>
where
    T: Configuration + ConfigFile,
{
    let config_dir = CONFIG_DIR
        .get_or_init(|| {
            log::warn!("no configuration location specified; using binary directory!");

            ConfigDir {
                path: crate::app_dir(),
            }
        })
        .path
        .as_path();

    std::fs::create_dir_all(config_dir).context(FileSystemSnafu { path: config_dir })?;

    let config_path = T::path();

    if !config_path.exists() {
        if let Some(default) = T::generate_placeholder() {
            let default = {
                toml::to_string_pretty(&default).map_err(|e| {
                    ConfigEntrySnafu {
                        reason: format!("{e}"),
                    }
                    .build()
                })?
            };

            let dir = config_path.parent().ok_or({
                FileSystemSnafu {
                    path: &config_path.clone(),
                }
                .into_error(std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    "parent not valid!",
                ))
            })?;

            std::fs::create_dir_all(dir).context(FileSystemSnafu {
                path: &config_path.clone(),
            })?;

            std::fs::write(&config_path, default).context(FileSystemSnafu {
                path: &config_path.clone(),
            })?;
        } else {
            return Err(ConfigFileSnafu.into_error(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("missing config file '{}'", config_path.display()),
            )));
        }
    }

    if !config_path.is_file() {
        return Err(ConfigFileSnafu.into_error(std::io::Error::new(
            std::io::ErrorKind::IsADirectory,
            format!(
                "'{}' is a directory! (must be a file)",
                config_path.display()
            ),
        )));
    }

    if config_path.extension().and_then(|e| e.to_str()) != Some("toml") {
        return Err(ConfigFileSnafu.into_error(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "config file must be a toml file!",
        )));
    }

    let content = std::fs::read(&config_path).context(FileSystemSnafu {
        path: &config_path.clone(),
    })?;

    let canon_config_file = std::fs::canonicalize(&config_path).unwrap();
    log::info!(
        "loaded configuration '{}'",
        canon_config_file.as_path().to_string_lossy()
    );

    toml::from_slice(&content).map_err(|e| {
        ConfigEntrySnafu {
            reason: format!("{e}"),
        }
        .build()
    })
}

pub(crate) mod app {
    use crate::config;

    pub fn load_settings() -> (BaseConfig, BaseSecret) {
        let config = config::load::<BaseConfig>().unwrap();
        let secrets = config::load::<BaseSecret>().unwrap();
        (config, secrets)
    }

    /////////////////////////////////////////////////////////////

    #[derive(Debug, serde::Deserialize, serde::Serialize)]
    pub struct ServerConfig {
        pub port: u16,
        pub log_level: String,
    }
    impl Default for ServerConfig {
        fn default() -> Self {
            Self {
                port: 4700,
                log_level: "info".into(),
            }
        }
    }

    #[derive(Debug, serde::Deserialize, serde::Serialize)]
    pub struct DatabaseConfig {
        pub host: String,
        pub port: u16,
        pub user: String,
        pub db_name: String,
    }
    impl Default for DatabaseConfig {
        fn default() -> Self {
            Self {
                host: "localhost".into(),
                port: 5499,
                user: "app".into(),
                db_name: "app".into(),
            }
        }
    }

    #[derive(Debug, serde::Deserialize, serde::Serialize, Default)]
    pub struct BaseConfig {
        pub server: ServerConfig,
        pub database: DatabaseConfig,
    }
    impl config::ConfigFile for BaseConfig {
        const FILE_NAME: &'static str = "app.toml";
    }

    /////////////////////////////////////////////////////////////

    #[derive(Debug, serde::Deserialize, Default)]
    pub struct ServerAuth {
        pub jwt_secret: secrecy::SecretString,
        pub admin_password: secrecy::SecretString,
    }

    #[derive(Debug, serde::Deserialize, Default)]
    pub struct DatabaseSecrets {
        pub password: secrecy::SecretString,
    }

    #[derive(Debug, serde::Deserialize)]
    pub struct BaseSecret {
        pub auth: ServerAuth,
        pub database: DatabaseSecrets,
    }
    impl config::ConfigFile for BaseSecret {
        const FILE_NAME: &'static str = "secrets.toml";
    }
    impl config::Configuration for BaseSecret {
        fn generate_placeholder() -> Option<toml::Value>
        where
            Self: Sized,
        {
            use rand::RngExt;
            use toml::Value;
            use toml::map::Map;

            fn generate_random_string(len: usize) -> String {
                const CHARSET: &[u8] =
                    b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";

                let mut rng = rand::rng();

                (0..len)
                    .map(|_| CHARSET[rng.random_range(0..CHARSET.len())] as char)
                    .collect()
            }

            let mut auth = Map::new();
            auth.insert(
                "jwt_secret".into(),
                Value::String(generate_random_string(64)),
            );
            auth.insert(
                "admin_password".into(),
                Value::String(generate_random_string(16)),
            );

            let mut database = Map::new();
            database.insert("password".into(), Value::String("<<changeme>>".into()));

            let mut root = Map::new();
            root.insert("auth".into(), Value::Table(auth));
            root.insert("database".into(), Value::Table(database));

            Some(Value::Table(root))
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[derive(Debug, serde::Deserialize, serde::Serialize, Default)]
    struct DummyConfig {
        value: u32,
    }
    impl ConfigFile for DummyConfig {
        const FILE_NAME: &'static str = "dummy.toml";
    }

    #[test]
    fn load_not_existing() -> Result<(), String> {
        set_path("../../conf/_test");

        let config = load::<DummyConfig>().unwrap();
        let path = crate::app_dir()
            .join("..")
            .join("..")
            .join("conf")
            .join("_test")
            .join("dummy.toml");

        if !path.exists() || !path.is_file() {
            return Err("config file does not exist!".into());
        }

        assert!(config.value == 0);

        Ok(())
    }
}
