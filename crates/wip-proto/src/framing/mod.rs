//! Framing of envelopes on a byte stream: each frame is a 4-byte little-endian length followed by
//! that many bytes of encoded [`Envelope`](crate::Envelope).

mod framed_stream;

// ---------------------------------------------------------------------------------------------- //

pub use crate::framing::framed_stream::{FramedStream, MAX_FRAME_LEN};
