/// How the server reaches a repository, read from the form of its URL.
///
/// Not `#[non_exhaustive]`: the server matches it exhaustively, so a new
/// transport fails to compile until the server knows how to sign in over it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transport {
    /// `user@host:path` or `ssh://user@host/path`. Signs in with the SSH
    /// agent's key, as the user the URL names.
    Ssh,
    /// `https://[user@]host/path`. Needs no credentials for a public
    /// repository. For a private one, git's credential helper supplies them.
    Https,
    /// A path on this machine (`/srv/repo.git`, `C:/repos/repo`,
    /// `../repo`) or a `file://` URL. Needs no credentials.
    Local,
}
