//! Platform credentials, read from files of a mounted Kubernetes Secret.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use thiserror::Error;

/// A secret string. Never printed: `Debug` is redacted and there is no `Display`.
pub struct Secret(String);

impl Secret {
    pub(crate) fn new(value: String) -> Self {
        Self(value)
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(<redacted>)")
    }
}

/// Username and password for a tipping platform.
pub struct Credentials {
    username: Secret,
    password: Secret,
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credentials")
            .field("username", &self.username)
            .field("password", &self.password)
            .finish()
    }
}

/// A browser login cookie (`Cookie` header value, one or more `name=value`
/// pairs). Never printed: `Debug` is redacted.
pub struct SessionCookie {
    pairs: Vec<Secret>,
}

impl fmt::Debug for SessionCookie {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SessionCookie(<redacted>)")
    }
}

/// Attribute names of `Set-Cookie`; a pasted `Set-Cookie` line is not a
/// `Cookie` header and is rejected.
const COOKIE_ATTRIBUTES: [&str; 7] = [
    "path", "domain", "expires", "max-age", "secure", "httponly", "samesite",
];

/// RFC 6265 cookie name: an RFC 2616 token (visible ASCII without separators).
fn is_token(name: &str) -> bool {
    const SEPARATORS: &[u8] = b"()<>@,;:\\\"/[]?={}";
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_graphic() && !SEPARATORS.contains(&b))
}

impl SessionCookie {
    /// Parses a `Cookie` header value (`name=value` or `n1=v1; n2=v2`); an
    /// optional `Cookie:` prefix is tolerated. Errors never contain the value.
    pub fn parse(raw: String) -> Result<Self, CredentialsError> {
        const PREFIX: &str = "cookie:";
        let raw = trim_one_newline(raw);
        let mut s = raw.trim();
        if let Some(head) = s.get(..PREFIX.len())
            && head.eq_ignore_ascii_case(PREFIX)
        {
            s = s.get(PREFIX.len()..).unwrap_or_default().trim();
        }
        if s.chars().any(char::is_control) {
            return Err(CredentialsError::InvalidCookie(
                "contains control characters (e.g. a line break)",
            ));
        }
        let mut pairs = Vec::new();
        for segment in s.split(';').map(str::trim).filter(|p| !p.is_empty()) {
            let Some((name, value)) = segment.split_once('=') else {
                return Err(CredentialsError::InvalidCookie(
                    "expected name=value pairs separated by ';'",
                ));
            };
            if !is_token(name) {
                return Err(CredentialsError::InvalidCookie("invalid cookie name"));
            }
            if COOKIE_ATTRIBUTES
                .iter()
                .any(|a| name.eq_ignore_ascii_case(a))
            {
                return Err(CredentialsError::InvalidCookie(
                    "contains Set-Cookie attributes, expected the Cookie request header value",
                ));
            }
            if value.is_empty() {
                return Err(CredentialsError::InvalidCookie("empty cookie value"));
            }
            pairs.push(Secret(segment.to_owned()));
        }
        if pairs.is_empty() {
            return Err(CredentialsError::InvalidCookie("empty"));
        }
        Ok(Self { pairs })
    }

    /// The `name=value` pairs.
    pub(crate) fn pairs(&self) -> impl Iterator<Item = &str> {
        self.pairs.iter().map(Secret::expose)
    }
}

/// What a tenant can log in with: a browser login cookie, username and
/// password, or both (the cookie is tried first).
pub struct LoginSecrets {
    pub cookie: Option<SessionCookie>,
    pub password: Option<Credentials>,
}

impl fmt::Debug for LoginSecrets {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoginSecrets")
            .field("cookie", &self.cookie)
            .field("password", &self.password)
            .finish()
    }
}

#[derive(Debug, Error)]
pub enum CredentialsError {
    #[error("credential '{0}' is empty")]
    Empty(&'static str),
    #[error("could not read credentials file {}: {source}", path.display())]
    Read { path: PathBuf, source: io::Error },
    #[error("login cookie is malformed: {0}")]
    InvalidCookie(&'static str),
    #[error(
        "no credentials found in {}: need a 'cookie' file or 'username' and 'password' files",
        dir.display()
    )]
    Missing { dir: PathBuf },
}

/// Removes exactly one trailing `\n` or `\r\n` (as left by `echo` or editors).
fn trim_one_newline(mut s: String) -> String {
    if s.ends_with("\r\n") {
        s.truncate(s.len() - 2);
    } else if s.ends_with('\n') {
        s.truncate(s.len() - 1);
    }
    s
}

impl Credentials {
    pub fn from_parts(username: String, password: String) -> Result<Self, CredentialsError> {
        let username = trim_one_newline(username);
        let password = trim_one_newline(password);
        if username.is_empty() {
            return Err(CredentialsError::Empty("username"));
        }
        if password.is_empty() {
            return Err(CredentialsError::Empty("password"));
        }
        Ok(Self {
            username: Secret(username),
            password: Secret(password),
        })
    }

    pub fn username(&self) -> &Secret {
        &self.username
    }

    pub fn password(&self) -> &Secret {
        &self.password
    }
}

async fn read_file(path: PathBuf) -> Result<String, CredentialsError> {
    tokio::fs::read_to_string(&path)
        .await
        .map_err(|source| CredentialsError::Read { path, source })
}

/// Like [`read_file`], but a missing file is `None`.
async fn read_optional(path: PathBuf) -> Result<Option<String>, CredentialsError> {
    match tokio::fs::read_to_string(&path).await {
        Ok(s) => Ok(Some(s)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(source) => Err(CredentialsError::Read { path, source }),
    }
}

/// Loads and parses the `cookie` file in `dir`; `None` if it does not exist.
pub async fn load_cookie_if_present(dir: &Path) -> Result<Option<SessionCookie>, CredentialsError> {
    read_optional(dir.join("cookie"))
        .await?
        .map(SessionCookie::parse)
        .transpose()
}

/// Loads the login secrets from files in `dir`: `cookie` and/or `username`
/// plus `password`. At least one of the two must be present.
pub async fn load(dir: &Path) -> Result<LoginSecrets, CredentialsError> {
    let cookie = load_cookie_if_present(dir).await?;
    let username = read_optional(dir.join("username")).await?;
    let password = read_optional(dir.join("password")).await?;
    let missing = |name: &str| CredentialsError::Read {
        path: dir.join(name),
        source: io::ErrorKind::NotFound.into(),
    };
    let password = match (username, password) {
        (None, None) => None,
        (Some(_), None) => return Err(missing("password")),
        (None, Some(_)) => return Err(missing("username")),
        (Some(u), Some(p)) => Some(Credentials::from_parts(u, p)?),
    };
    if cookie.is_none() && password.is_none() {
        return Err(CredentialsError::Missing {
            dir: dir.to_path_buf(),
        });
    }
    Ok(LoginSecrets { cookie, password })
}

/// Loads a single secret value (e.g. a notifier URL) from `path`, with one
/// trailing newline removed. `what` names the value in errors.
pub async fn load_secret(path: &Path, what: &'static str) -> Result<Secret, CredentialsError> {
    let value = trim_one_newline(read_file(path.to_path_buf()).await?);
    if value.is_empty() {
        return Err(CredentialsError::Empty(what));
    }
    Ok(Secret(value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_one_trailing_newline() {
        let c = Credentials::from_parts("test-user\n".into(), "hunter2\r\n".into()).unwrap();
        assert_eq!(c.username().expose(), "test-user");
        assert_eq!(c.password().expose(), "hunter2");

        let c = Credentials::from_parts("test-user\n\n".into(), "hunter2 ".into()).unwrap();
        assert_eq!(c.username().expose(), "test-user\n");
        assert_eq!(c.password().expose(), "hunter2 ");
    }

    #[test]
    fn rejects_empty() {
        assert!(matches!(
            Credentials::from_parts("\n".into(), "hunter2".into()),
            Err(CredentialsError::Empty("username"))
        ));
        assert!(matches!(
            Credentials::from_parts("test-user".into(), String::new()),
            Err(CredentialsError::Empty("password"))
        ));
    }

    #[test]
    fn debug_is_redacted() {
        let c = Credentials::from_parts("test-user".into(), "hunter2".into()).unwrap();
        for s in [
            format!("{c:?}"),
            format!("{:?}", c.username()),
            format!("{:?}", c.password()),
        ] {
            assert!(!s.contains("test-user"), "{s}");
            assert!(!s.contains("hunter2"), "{s}");
        }
    }

    #[tokio::test]
    async fn load_secret_trims_and_rejects_empty() {
        let dir = std::env::temp_dir().join(format!("betbot-secret-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("url");
        std::fs::write(&path, "ntfy://example.test/topic\n").unwrap();
        let s = load_secret(&path, "url").await.unwrap();
        assert_eq!(s.expose(), "ntfy://example.test/topic");
        std::fs::write(&path, "\n").unwrap();
        let err = load_secret(&path, "url").await.unwrap_err();
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(matches!(err, CredentialsError::Empty("url")));
    }

    #[tokio::test]
    async fn load_nonexistent_dir_reports_path() {
        let dir = Path::new("/nonexistent/betbot-test");
        let err = load(dir).await.unwrap_err();
        match &err {
            CredentialsError::Missing { dir: d } => assert_eq!(d, dir),
            other => panic!("unexpected error {other:?}"),
        }
        let msg = err.to_string();
        assert!(msg.contains("/nonexistent/betbot-test"), "{msg}");
        assert!(msg.contains("'cookie'"), "{msg}");
    }

    fn cookie(raw: &str) -> Result<Vec<String>, CredentialsError> {
        SessionCookie::parse(raw.into()).map(|c| c.pairs().map(str::to_owned).collect())
    }

    #[test]
    fn cookie_parses_pairs() {
        assert_eq!(cookie("login=abc").unwrap(), ["login=abc"]);
        assert_eq!(cookie("login=abc\n").unwrap(), ["login=abc"]);
        assert_eq!(cookie("  login=abc  \r\n").unwrap(), ["login=abc"]);
        assert_eq!(
            cookie("login=abc; kt_session=x=y==;other=1;").unwrap(),
            ["login=abc", "kt_session=x=y==", "other=1"]
        );
        assert_eq!(cookie("Cookie: a=1; b=2").unwrap(), ["a=1", "b=2"]);
        assert_eq!(cookie("cookie:a=1").unwrap(), ["a=1"]);
    }

    #[test]
    fn cookie_rejects_malformed() {
        for raw in [
            "",
            "\n",
            " ; ",
            "Cookie:",
            "loginabc",
            "login=",
            "=abc",
            "lo gin=abc",
            "login=abc; Path=/",
            "login=abc; HttpOnly",
            "login=abc; domain=kicktipp.de",
            "login=abc\nother=def",
            "login=abc\rother=def",
            "login=a\tbc",
        ] {
            let err = cookie(raw).unwrap_err();
            assert!(
                matches!(err, CredentialsError::InvalidCookie(_)),
                "{raw:?}: {err:?}"
            );
            assert!(!err.to_string().contains("abc"), "{err}");
        }
    }

    #[test]
    fn cookie_debug_is_redacted() {
        let c = SessionCookie::parse("login=s3cr3t".into()).unwrap();
        let creds = Credentials::from_parts("test-user".into(), "hunter2".into()).unwrap();
        let secrets = LoginSecrets {
            cookie: Some(c),
            password: Some(creds),
        };
        let s = format!("{secrets:?} {:?}", secrets.cookie);
        for secret in ["s3cr3t", "login=", "test-user", "hunter2"] {
            assert!(!s.contains(secret), "{s}");
        }
        assert!(s.contains("SessionCookie(<redacted>)"), "{s}");
    }

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(tag: &str, files: &[(&str, &str)]) -> Self {
            let dir =
                std::env::temp_dir().join(format!("betbot-creds-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            for (name, content) in files {
                std::fs::write(dir.join(name), content).unwrap();
            }
            Self(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[tokio::test]
    async fn load_cookie_and_or_password() {
        let d = TempDir::new("cookie", &[("cookie", "login=abc\n")]);
        let s = load(&d.0).await.unwrap();
        assert_eq!(s.cookie.unwrap().pairs().collect::<Vec<_>>(), ["login=abc"]);
        assert!(s.password.is_none());

        let d = TempDir::new("pw", &[("username", "test-user"), ("password", "hunter2")]);
        let s = load(&d.0).await.unwrap();
        assert!(s.cookie.is_none());
        assert_eq!(s.password.unwrap().username().expose(), "test-user");

        let d = TempDir::new(
            "both",
            &[
                ("cookie", "login=abc"),
                ("username", "test-user"),
                ("password", "hunter2"),
            ],
        );
        let s = load(&d.0).await.unwrap();
        assert!(s.cookie.is_some() && s.password.is_some());

        let d = TempDir::new("none", &[]);
        let err = load(&d.0).await.unwrap_err();
        assert!(matches!(err, CredentialsError::Missing { .. }), "{err:?}");

        let d = TempDir::new("user-only", &[("username", "test-user")]);
        let err = load(&d.0).await.unwrap_err();
        match &err {
            CredentialsError::Read { path, source } => {
                assert_eq!(path, &d.0.join("password"));
                assert_eq!(source.kind(), io::ErrorKind::NotFound);
            }
            other => panic!("unexpected error {other:?}"),
        }

        let d = TempDir::new("bad-cookie", &[("cookie", "login=abc; Path=/")]);
        let err = load(&d.0).await.unwrap_err();
        assert!(matches!(err, CredentialsError::InvalidCookie(_)), "{err:?}");
        assert!(load_cookie_if_present(&d.0).await.is_err());

        let d = TempDir::new("no-cookie", &[]);
        assert!(load_cookie_if_present(&d.0).await.unwrap().is_none());
    }
}
