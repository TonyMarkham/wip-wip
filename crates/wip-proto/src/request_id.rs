use crate::WipProtoError;

// ---------------------------------------------------------------------------------------------- //

use std::{fmt, num::NonZeroU64};

/// The id of a request, carried in [`Envelope::id`](crate::Envelope::id). A response carries the
/// id of the request it answers.
///
/// Zero is not a valid id: it is the proto3 default, so it means the sender never set the field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RequestId(NonZeroU64);

impl RequestId {
    /// The id of the first request a client sends.
    pub const FIRST: Self = Self(NonZeroU64::MIN);
}

impl From<RequestId> for u64 {
    fn from(id: RequestId) -> Self {
        id.0.get()
    }
}

impl TryFrom<u64> for RequestId {
    type Error = WipProtoError;

    /// # Errors
    ///
    /// Returns [`WipProtoError::InvalidRequestId`] when `id` is zero.
    fn try_from(id: u64) -> Result<Self, Self::Error> {
        NonZeroU64::new(id).map(Self).ok_or_else(|| {
            WipProtoError::invalid_request_id(
                "request id 0 is not valid: the envelope's id field was never set".to_owned(),
            )
        })
    }
}

impl fmt::Display for RequestId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
