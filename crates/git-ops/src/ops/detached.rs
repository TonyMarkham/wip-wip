/// Where a [`Remote`](crate::Remote) given by URL alone comes from: no local
/// repository. Such a remote can list its branches, but not be fetched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Detached;
