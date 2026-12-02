//! A message on a stream: one envelope and at most one attachment, under one layout for every
//! application, so that a relay or a tool can carry a message without knowing what it asks.
//!
//! ```text
//! envelope length (4 bytes, big-endian) | the envelope's exact bytes
//! [ attachment length (8 bytes, big-endian) | exactly that many bytes ]
//! end of stream
//! ```
//!
//! The attachment is outside the envelope and inside the same message, and no signature covers it
//! directly: a component of the envelope names it with a [`ContentRef`], so that a signature over
//! the envelope covers the attachment through its hash. The stream ending right after the envelope
//! means there is none; an attachment may be empty. What the envelope asks says whether an
//! attachment is required and which `ContentRef` it answers.
//!
//! A receiver reads the envelope with [`read_envelope`] and decides whether to act on it before it
//! reads anything more. It then reads the attachment that `ContentRef` names with
//! [`read_attachment`], which checks its length and hash, or, when what is asked takes none, the
//! end of the stream with [`read_end`]. A relay, which knows no operation, learns from
//! [`open_attachment`] whether an attachment follows and its length, and passes its bytes on as
//! they arrive with [`write_with_attachment`]. Every length is checked against the reader's own
//! limit before any byte it counts is read.

use std::io;
use std::pin::Pin;
use std::task::{ready, Context, Poll};

use sha2::{Digest, Sha256};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, ReadBuf};

use crate::{ContentRef, DecodeError, Envelope, Limits};

#[cfg(test)]
mod tests;

/// Why a message was not sent.
#[derive(Debug, thiserror::Error)]
pub enum SendError {
    #[error("the stream failed: {0}")]
    Io(#[from] io::Error),
    #[error("the envelope is {length} bytes, more than its 4-byte length can say")]
    EnvelopeTooLong { length: usize },
    #[error("the attachment ended after {sent} of the {length} bytes its length states")]
    ShortAttachment { sent: u64, length: u64 },
    #[error("the attachment goes on past the {length} bytes its length states")]
    LongAttachment { length: u64 },
}

/// Why a message was not received.
#[derive(Debug, thiserror::Error)]
pub enum ReceiveError {
    #[error("the stream failed: {0}")]
    Io(#[from] io::Error),
    #[error("the stream ended inside the message")]
    Truncated,
    #[error("the envelope is {length} bytes, more than the {limit} this reader takes")]
    EnvelopeOverLimit { length: u32, limit: u32 },
    #[error("the envelope does not decode: {0}")]
    Decode(#[from] DecodeError),
    #[error("the stream ends after the envelope, where an attachment is required")]
    NoAttachment,
    #[error("an attachment follows the envelope, where none is taken")]
    UnexpectedAttachment,
    #[error("the attachment is {length} bytes, more than the {limit} this reader takes")]
    AttachmentOverLimit { length: u64, limit: u64 },
    #[error("the attachment is {length} bytes, where its reference says {expected}")]
    LengthMismatch { length: u64, expected: u64 },
    #[error("the stream ended after {received} of the attachment's {expected} bytes")]
    ShortAttachment { received: u64, expected: u64 },
    #[error("the attachment's SHA-256 is not the one its reference states")]
    WrongHash,
    #[error("bytes follow the attachment")]
    TrailingBytes,
}

/// How much of an attachment is read at a time.
const CHUNK: usize = 64 * 1024;

/// Writes `envelope` as a message without an attachment, then ends the stream.
pub async fn write<W: AsyncWrite + Unpin>(stream: &mut W, envelope: &Envelope) -> Result<(), SendError> {
    write_envelope(stream, envelope).await?;
    stream.shutdown().await?;
    Ok(())
}

/// Writes `envelope` and an attachment of `length` bytes, read from `attachment` until it ends, as
/// one message, then ends the stream. The stream states `length` before the attachment's bytes, so
/// an `attachment` that ends sooner or goes on longer is refused, and nothing past `length` is
/// written. The final byte is withheld until the source confirms EOF, so a source or framing
/// error cannot leave a complete message downstream even if the output stream closes normally.
pub async fn write_with_attachment<W, A>(stream: &mut W, envelope: &Envelope, length: u64, attachment: &mut A) -> Result<(), SendError>
where
    W: AsyncWrite + Unpin,
    A: AsyncRead + Unpin,
{
    write_envelope(stream, envelope).await?;
    let header = length.to_be_bytes();
    stream.write_all(&header[..7]).await?;
    // An empty attachment has no payload byte to withhold: keep the header incomplete instead.
    let mut last = header[7];
    if length != 0 {
        stream.write_all(&header[7..]).await?;
    }
    let mut chunk = vec![0; (CHUNK as u64).min(length.max(1)) as usize];
    let mut sent = 0;
    while sent < length {
        let want = (chunk.len() as u64).min(length - sent) as usize;
        let read = attachment.read(&mut chunk[..want]).await?;
        if read == 0 {
            return Err(SendError::ShortAttachment { sent, length });
        }
        sent += read as u64;
        if sent == length {
            last = chunk[read - 1];
            stream.write_all(&chunk[..read - 1]).await?;
        } else {
            stream.write_all(&chunk[..read]).await?;
        }
    }
    if attachment.read(&mut [0]).await? != 0 {
        return Err(SendError::LongAttachment { length });
    }
    stream.write_all(&[last]).await?;
    stream.shutdown().await?;
    Ok(())
}

/// Writes the envelope's length, then its exact bytes.
async fn write_envelope<W: AsyncWrite + Unpin>(stream: &mut W, envelope: &Envelope) -> Result<(), SendError> {
    let bytes = envelope.bytes();
    let length = u32::try_from(bytes.len()).map_err(|_| SendError::EnvelopeTooLong { length: bytes.len() })?;
    stream.write_all(&length.to_be_bytes()).await?;
    stream.write_all(bytes).await?;
    Ok(())
}

/// Reads a message's envelope: its length, refused beyond `max_length` before any of the envelope
/// is read, then its bytes, decoded within `limits`.
pub async fn read_envelope<R: AsyncRead + Unpin>(stream: &mut R, max_length: u32, limits: &Limits) -> Result<Envelope, ReceiveError> {
    let mut length = [0; 4];
    if !read_or_end(stream, &mut length).await? {
        return Err(ReceiveError::Truncated);
    }
    let length = u32::from_be_bytes(length);
    if length > max_length {
        return Err(ReceiveError::EnvelopeOverLimit { length, limit: max_length });
    }
    let mut bytes = vec![0; length as usize];
    if !bytes.is_empty() && !read_or_end(stream, &mut bytes).await? {
        return Err(ReceiveError::Truncated);
    }
    Ok(Envelope::decode(bytes.into(), limits)?)
}

/// Reads what follows a message's envelope: `None` where the stream ends right after it, or the
/// attachment, whose length is refused beyond `max_length` before any of its bytes is read.
pub async fn open_attachment<R: AsyncRead + Unpin>(stream: &mut R, max_length: u64) -> Result<Option<Attachment<'_, R>>, ReceiveError> {
    let mut length = [0; 8];
    if !read_or_end(stream, &mut length).await? {
        return Ok(None);
    }
    let length = u64::from_be_bytes(length);
    if length > max_length {
        return Err(ReceiveError::AttachmentOverLimit { length, limit: max_length });
    }
    Ok(Some(Attachment { stream, length, remaining: length, ended: false, trailing: false }))
}

/// An attachment as it arrives: the length the stream states for it, and its bytes, which reading
/// this gives as they arrive. Reading ends once all of them are read and the stream has ended after
/// them; a stream that ends sooner fails the read as cut short, and one that goes on after them as
/// holding bytes no message has.
#[derive(Debug)]
pub struct Attachment<'s, R> {
    stream: &'s mut R,
    length: u64,
    /// How many of its bytes are yet to be read.
    remaining: u64,
    /// Whether the stream was found to end after the attachment.
    ended: bool,
    /// A trailing byte was consumed; this frame must never later report a clean EOF.
    trailing: bool,
}

impl<R: AsyncRead + Unpin> Attachment<'_, R> {
    /// The attachment's length, as the stream states it before its bytes.
    pub fn length(&self) -> u64 {
        self.length
    }

    /// Reads the next of the attachment's bytes into `buf`, giving how many, and 0 once all of
    /// them are read and the stream has ended after them.
    async fn read_checked(&mut self, buf: &mut [u8]) -> Result<usize, ReceiveError> {
        std::future::poll_fn(|cx| {
            let mut read = ReadBuf::new(&mut *buf);
            ready!(self.poll_read_checked(cx, &mut read))?;
            Poll::Ready(Ok(read.filled().len()))
        })
        .await
    }

    /// Reads the next of the attachment's bytes into `buf`, never past the attachment's end, and
    /// once they are all read, checks that the stream ends after them.
    fn poll_read_checked(&mut self, cx: &mut Context<'_>, buf: &mut ReadBuf<'_>) -> Poll<Result<(), ReceiveError>> {
        if buf.remaining() == 0 {
            return Poll::Ready(Ok(()));
        }
        if self.trailing {
            return Poll::Ready(Err(ReceiveError::TrailingBytes));
        }
        if self.remaining == 0 {
            if !self.ended {
                let mut after = [0; 1];
                let mut after = ReadBuf::new(&mut after);
                ready!(Pin::new(&mut *self.stream).poll_read(cx, &mut after))?;
                if !after.filled().is_empty() {
                    self.trailing = true;
                    return Poll::Ready(Err(ReceiveError::TrailingBytes));
                }
                self.ended = true;
            }
            return Poll::Ready(Ok(()));
        }
        let want = (buf.remaining() as u64).min(self.remaining) as usize;
        let mut within = ReadBuf::new(buf.initialize_unfilled_to(want));
        ready!(Pin::new(&mut *self.stream).poll_read(cx, &mut within))?;
        let read = within.filled().len();
        if read == 0 {
            return Poll::Ready(Err(ReceiveError::ShortAttachment { received: self.length - self.remaining, expected: self.length }));
        }
        buf.advance(read);
        self.remaining -= read as u64;
        Poll::Ready(Ok(()))
    }
}

/// The attachment's bytes, for whatever reads a stream: a stream cut short fails the read as an
/// unexpected end, and bytes after the attachment as invalid data, each carrying the
/// [`ReceiveError`] that says which.
impl<R: AsyncRead + Unpin> AsyncRead for Attachment<'_, R> {
    fn poll_read(self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
        self.get_mut().poll_read_checked(cx, buf).map_err(|error| match error {
            ReceiveError::Io(error) => error,
            short @ ReceiveError::ShortAttachment { .. } => io::Error::new(io::ErrorKind::UnexpectedEof, short),
            other => io::Error::new(io::ErrorKind::InvalidData, other),
        })
    }
}

/// Reads the attachment that follows the envelope, which `expected` names, into `spool` while
/// hashing it, then the end of the stream. It refuses an `expected` length beyond `max_length`
/// before reading anything, an attachment whose length is not the one `expected` states, one cut
/// short, bytes after it, and one whose hash is not the one `expected` states.
///
/// `spool` receives the bytes before they are checked: unless this returns `Ok`, discard what it
/// holds.
pub async fn read_attachment<R, W>(stream: &mut R, expected: &ContentRef, max_length: u64, spool: &mut W) -> Result<(), ReceiveError>
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin,
{
    if expected.length > max_length {
        return Err(ReceiveError::AttachmentOverLimit { length: expected.length, limit: max_length });
    }
    let mut attachment = open_attachment(stream, max_length).await?.ok_or(ReceiveError::NoAttachment)?;
    if attachment.length() != expected.length {
        return Err(ReceiveError::LengthMismatch { length: attachment.length(), expected: expected.length });
    }

    let mut hasher = Sha256::new();
    // Sizes are compared as u64, which holds any length on any target, before they become usize.
    // Even an empty attachment needs a nonempty read buffer to verify the end of its stream.
    let mut chunk = vec![0; (CHUNK as u64).min(expected.length.max(1)) as usize];
    loop {
        let read = attachment.read_checked(&mut chunk).await?;
        if read == 0 {
            break;
        }
        hasher.update(&chunk[..read]);
        spool.write_all(&chunk[..read]).await?;
    }
    if <[u8; 32]>::from(hasher.finalize()) != expected.sha256 {
        return Err(ReceiveError::WrongHash);
    }
    spool.flush().await?;
    Ok(())
}

/// Reads the end of the stream right after the envelope, where what the envelope asks takes no
/// attachment.
pub async fn read_end<R: AsyncRead + Unpin>(stream: &mut R) -> Result<(), ReceiveError> {
    match at_end(stream).await? {
        true => Ok(()),
        false => Err(ReceiveError::UnexpectedAttachment),
    }
}

/// Fills `buffer` from `stream`, or finds the stream ended before its first byte, which gives
/// `false`. A stream that ends after its first byte and before its last is cut short.
async fn read_or_end<R: AsyncRead + Unpin>(stream: &mut R, buffer: &mut [u8]) -> Result<bool, ReceiveError> {
    let mut filled = 0;
    while filled < buffer.len() {
        match stream.read(&mut buffer[filled..]).await? {
            0 if filled == 0 => return Ok(false),
            0 => return Err(ReceiveError::Truncated),
            read => filled += read,
        }
    }
    Ok(true)
}

/// Whether the stream has ended.
async fn at_end<R: AsyncRead + Unpin>(stream: &mut R) -> Result<bool, ReceiveError> {
    Ok(stream.read(&mut [0]).await? == 0)
}
