use crate::{Envelope, WipProtoError, WipProtoResult};

// ---------------------------------------------------------------------------------------------- //

use std::io::{ErrorKind, Read, Write};

use prost::Message;

/// The largest encoded [`Envelope`] a frame may carry, in bytes. A length prefix above this is
/// rejected before any memory is allocated for the frame.
pub const MAX_FRAME_LEN: u32 = 16 * 1024 * 1024;

/// The size of a frame's length prefix: one little-endian `u32`.
const LEN_PREFIX_LEN: usize = size_of::<u32>();

/// Reads and writes length-prefixed [`Envelope`] frames on a byte stream.
///
/// Each frame is a 4-byte little-endian length followed by that many bytes of encoded
/// [`Envelope`]. The length never exceeds [`MAX_FRAME_LEN`].
#[derive(Debug)]
pub struct FramedStream<S> {
    stream: S,
    /// Holds one frame at a time, reused between frames so most reads and writes do not allocate.
    buffer: Vec<u8>,
}

impl<S> FramedStream<S> {
    /// Wraps `stream` so envelopes can be read from and written to it.
    pub const fn new(stream: S) -> Self {
        Self {
            stream,
            buffer: Vec::new(),
        }
    }

    /// Returns the wrapped stream.
    pub fn into_inner(self) -> S {
        self.stream
    }
}

impl<S> FramedStream<S>
where
    S: Read,
{
    /// Reads the next frame and decodes its [`Envelope`].
    ///
    /// Returns `Ok(None)` when the stream ends cleanly between frames.
    ///
    /// # Errors
    ///
    /// Returns [`WipProtoError::Io`] when reading fails or the stream ends inside a frame,
    /// [`WipProtoError::FrameTooLarge`] when the length prefix exceeds [`MAX_FRAME_LEN`], and
    /// [`WipProtoError::Decode`] when the frame is not a valid `Envelope`.
    pub fn read_envelope(&mut self) -> WipProtoResult<Option<Envelope>> {
        let mut prefix = [0_u8; LEN_PREFIX_LEN];
        let mut filled = 0_usize;
        while filled < LEN_PREFIX_LEN {
            match self.stream.read(&mut prefix[filled..]) {
                Ok(0) if filled == 0 => return Ok(None),
                Ok(0) => {
                    return Err(WipProtoError::io(format!(
                        "failed to read a frame length prefix: the stream ended after {filled} of \
                         {LEN_PREFIX_LEN} bytes"
                    )));
                }
                Ok(read) => filled = filled.saturating_add(read),
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) => {
                    return Err(WipProtoError::io(format!(
                        "failed to read a frame length prefix: {e}"
                    )));
                }
            }
        }

        let frame_len = u32::from_le_bytes(prefix);
        if frame_len > MAX_FRAME_LEN {
            return Err(WipProtoError::frame_too_large(format!(
                "failed to read a frame: its length {frame_len} exceeds the maximum of \
                 {MAX_FRAME_LEN} bytes"
            )));
        }
        let frame_len = usize::try_from(frame_len).map_err(|e| {
            WipProtoError::frame_too_large(format!(
                "failed to read a frame: its length {frame_len} does not fit in memory: {e}"
            ))
        })?;

        self.buffer.clear();
        self.buffer.resize(frame_len, 0);
        self.stream.read_exact(&mut self.buffer).map_err(|e| {
            WipProtoError::io(format!("failed to read a frame of {frame_len} bytes: {e}"))
        })?;

        Envelope::decode(self.buffer.as_slice())
            .map(Some)
            .map_err(|e| {
                WipProtoError::decode(format!(
                    "failed to decode an envelope from a frame of {frame_len} bytes: {e}"
                ))
            })
    }
}

impl<S> FramedStream<S>
where
    S: Write,
{
    /// Encodes `envelope`, writes it as one frame and flushes the stream.
    ///
    /// # Errors
    ///
    /// Returns [`WipProtoError::FrameTooLarge`] when the encoded envelope exceeds
    /// [`MAX_FRAME_LEN`], [`WipProtoError::Encode`] when encoding fails, and
    /// [`WipProtoError::Io`] when writing or flushing fails.
    pub fn write_envelope(&mut self, envelope: &Envelope) -> WipProtoResult<()> {
        let encoded_len = envelope.encoded_len();
        let frame_len = u32::try_from(encoded_len)
            .ok()
            .filter(|frame_len| *frame_len <= MAX_FRAME_LEN)
            .ok_or_else(|| {
                WipProtoError::frame_too_large(format!(
                    "failed to write a frame: the envelope encodes to {encoded_len} bytes, more \
                     than the maximum of {MAX_FRAME_LEN}"
                ))
            })?;

        self.buffer.clear();
        self.buffer
            .reserve(LEN_PREFIX_LEN.saturating_add(encoded_len));
        self.buffer.extend_from_slice(&frame_len.to_le_bytes());
        envelope.encode(&mut self.buffer).map_err(|e| {
            WipProtoError::encode(format!(
                "failed to encode an envelope of {encoded_len} bytes: {e}"
            ))
        })?;

        self.stream.write_all(&self.buffer).map_err(|e| {
            WipProtoError::io(format!(
                "failed to write a frame of {encoded_len} bytes: {e}"
            ))
        })?;
        self.stream
            .flush()
            .map_err(|e| WipProtoError::io(format!("failed to flush the stream: {e}")))
    }
}
