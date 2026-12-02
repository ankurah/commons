//! A message on a stream, written and read: with and without an attachment, passed on by a relay
//! that knows no operation, and every way a sender can send one that a receiver must not act on,
//! each refused before any length it states is trusted.

use super::*;
use crate::test_components::{Deadline, Label};

const ENVELOPE_LIMIT: u32 = 64 * 1024;
const ATTACHMENT_LIMIT: u64 = 1024 * 1024;

fn envelope() -> Envelope {
    Envelope::new(Label { name: "Order 1001".into(), asked_by: None }).unwrap()
}

async fn written(envelope: &Envelope, attachment: Option<&[u8]>) -> Vec<u8> {
    let mut stream = Vec::new();
    match attachment {
        None => write(&mut stream, envelope).await.unwrap(),
        Some(mut bytes) => write_with_attachment(&mut stream, envelope, bytes.len() as u64, &mut bytes).await.unwrap(),
    }
    stream
}

/// The bytes of a message written by hand: the envelope's length and bytes, then whatever follows.
fn message(envelope: &Envelope, after: &[u8]) -> Vec<u8> {
    [&(envelope.bytes().len() as u32).to_be_bytes()[..], envelope.bytes(), after].concat()
}

/// An attachment's length and bytes.
fn attachment(declared: u64, bytes: &[u8]) -> Vec<u8> {
    [&declared.to_be_bytes()[..], bytes].concat()
}

#[tokio::test]
async fn a_message_is_laid_out_as_the_format_states() {
    let sent = envelope();
    assert_eq!(written(&sent, None).await, message(&sent, &[]));
    assert_eq!(written(&sent, Some(b"%PDF")).await, message(&sent, &attachment(4, b"%PDF")));
}

#[tokio::test]
async fn a_message_without_an_attachment_reads_as_its_envelope_then_the_end() {
    let sent = envelope();
    let bytes = written(&sent, None).await;
    let mut stream = bytes.as_slice();
    let received = read_envelope(&mut stream, ENVELOPE_LIMIT, &Limits::default()).await.unwrap();
    assert_eq!(received.bytes(), sent.bytes());
    read_end(&mut stream).await.unwrap();

    let mut stream = bytes.as_slice();
    read_envelope(&mut stream, ENVELOPE_LIMIT, &Limits::default()).await.unwrap();
    let mut spool = Vec::new();
    let required = read_attachment(&mut stream, &ContentRef::to(b""), ATTACHMENT_LIMIT, &mut spool).await;
    assert!(matches!(required, Err(ReceiveError::NoAttachment)), "{required:?}");
}

#[tokio::test]
async fn an_attachment_reads_into_the_spool_once_its_length_and_hash_match() {
    let document = vec![0x5a; 200 * 1024];
    let bytes = written(&envelope(), Some(&document)).await;
    let mut stream = bytes.as_slice();
    read_envelope(&mut stream, ENVELOPE_LIMIT, &Limits::default()).await.unwrap();
    let mut spool = Vec::new();
    read_attachment(&mut stream, &ContentRef::to(&document), ATTACHMENT_LIMIT, &mut spool).await.unwrap();
    assert_eq!(spool, document);
}

#[tokio::test]
async fn an_empty_attachment_is_an_attachment() {
    let bytes = written(&envelope(), Some(b"")).await;
    let mut stream = bytes.as_slice();
    read_envelope(&mut stream, ENVELOPE_LIMIT, &Limits::default()).await.unwrap();
    let mut spool = Vec::new();
    read_attachment(&mut stream, &ContentRef::to(b""), ATTACHMENT_LIMIT, &mut spool).await.unwrap();

    let mut stream = bytes.as_slice();
    read_envelope(&mut stream, ENVELOPE_LIMIT, &Limits::default()).await.unwrap();
    assert!(matches!(read_end(&mut stream).await, Err(ReceiveError::UnexpectedAttachment)));
}

/// What `read_attachment` makes of a message that holds `after` after its envelope, for an
/// attachment `expected` names.
async fn attachment_refusal(after: &[u8], expected: &ContentRef) -> ReceiveError {
    let bytes = message(&envelope(), after);
    let mut stream = bytes.as_slice();
    read_envelope(&mut stream, ENVELOPE_LIMIT, &Limits::default()).await.unwrap();
    read_attachment(&mut stream, expected, ATTACHMENT_LIMIT, &mut Vec::new()).await.unwrap_err()
}

#[tokio::test]
async fn an_attachment_cut_short_or_of_another_length_or_hash_is_refused() {
    let document = b"%PDF-1.7 the document";
    let expected = ContentRef::to(document);

    let short = attachment_refusal(&attachment(expected.length, &document[..10]), &expected).await;
    assert!(matches!(short, ReceiveError::ShortAttachment { received: 10, expected: 21 }), "{short}");

    let longer = attachment_refusal(&attachment(expected.length + 1, &[document.as_slice(), b"!"].concat()), &expected).await;
    assert!(matches!(longer, ReceiveError::LengthMismatch { length: 22, expected: 21 }), "{longer}");

    let mut altered = document.to_vec();
    altered[0] = b'!';
    let wrong = attachment_refusal(&attachment(expected.length, &altered), &expected).await;
    assert!(matches!(wrong, ReceiveError::WrongHash), "{wrong}");

    let trailing = attachment_refusal(&[attachment(expected.length, document), vec![0]].concat(), &expected).await;
    assert!(matches!(trailing, ReceiveError::TrailingBytes), "{trailing}");

    let cut = attachment_refusal(&expected.length.to_be_bytes()[..5], &expected).await;
    assert!(matches!(cut, ReceiveError::Truncated), "the stream ends inside the attachment's length: {cut}");
}

// Each length a sender states is weighed against the reader's limit before the reader takes a byte
// it counts, so a few bytes that state a vast length cost the reader nothing.
#[tokio::test]
async fn a_length_beyond_the_readers_limit_is_refused_before_any_byte_it_counts_is_read() {
    let vast = u32::MAX.to_be_bytes();
    let mut stream = vast.as_slice();
    let refused = read_envelope(&mut stream, ENVELOPE_LIMIT, &Limits::default()).await.unwrap_err();
    assert!(matches!(refused, ReceiveError::EnvelopeOverLimit { length: u32::MAX, limit: ENVELOPE_LIMIT }), "{refused}");

    let vast = ContentRef { sha256: [0; 32], length: u64::MAX };
    let refused = attachment_refusal(&attachment(u64::MAX, b""), &vast).await;
    assert!(matches!(refused, ReceiveError::AttachmentOverLimit { length: u64::MAX, limit: ATTACHMENT_LIMIT }), "{refused}");

    let mut stream = attachment(u64::MAX, b"");
    stream.extend([0; 16]);
    let refused = open_attachment(&mut stream.as_slice(), ATTACHMENT_LIMIT).await.unwrap_err();
    assert!(matches!(refused, ReceiveError::AttachmentOverLimit { length: u64::MAX, limit: ATTACHMENT_LIMIT }), "{refused}");
}

#[tokio::test]
async fn an_envelope_cut_short_or_malformed_is_refused() {
    let bytes = written(&envelope(), None).await;
    for len in [0, 3, 4, bytes.len() - 1] {
        let mut stream = &bytes[..len];
        let refused = read_envelope(&mut stream, ENVELOPE_LIMIT, &Limits::default()).await.unwrap_err();
        assert!(matches!(refused, ReceiveError::Truncated), "{len}: {refused}");
    }
    let not_an_envelope = [&3u32.to_be_bytes()[..], &[0x83, 0x01, 0x02]].concat();
    let mut stream = not_an_envelope.as_slice();
    let refused = read_envelope(&mut stream, ENVELOPE_LIMIT, &Limits::default()).await.unwrap_err();
    assert!(matches!(refused, ReceiveError::Decode(_)), "{refused}");
}

#[tokio::test]
async fn what_follows_the_envelope_says_whether_an_attachment_follows_and_its_length() {
    let after_the_envelope = |bytes: &[u8]| bytes[4 + envelope().bytes().len()..].to_vec();
    let none = after_the_envelope(&written(&envelope(), None).await);
    assert!(open_attachment(&mut none.as_slice(), ATTACHMENT_LIMIT).await.unwrap().is_none());
    for document in [&b""[..], b"%PDF"] {
        let follows = after_the_envelope(&written(&envelope(), Some(document)).await);
        let mut stream = follows.as_slice();
        let mut attachment = open_attachment(&mut stream, ATTACHMENT_LIMIT).await.unwrap().expect("an attachment follows");
        assert_eq!(attachment.length(), document.len() as u64);
        let mut read = Vec::new();
        attachment.read_to_end(&mut read).await.unwrap();
        assert_eq!(read, document);
    }
}

// Whatever reads the attachment's bytes as a stream learns that the message broke its layout from
// the read itself, as an unexpected end or as invalid data.
#[tokio::test]
async fn reading_an_attachment_cut_short_or_followed_by_bytes_fails() {
    for (after, kind) in [(attachment(4, b"%P"), io::ErrorKind::UnexpectedEof), (attachment(4, b"%PDF!"), io::ErrorKind::InvalidData)] {
        let mut stream = after.as_slice();
        let mut attachment = open_attachment(&mut stream, ATTACHMENT_LIMIT).await.unwrap().unwrap();
        let failed = attachment.read_to_end(&mut Vec::new()).await.unwrap_err();
        assert_eq!(failed.kind(), kind, "{failed}");
    }
}

#[tokio::test]
async fn an_attachment_that_ends_sooner_or_goes_on_longer_than_its_length_is_not_sent() {
    let mut stream = Vec::new();
    let refused = write_with_attachment(&mut stream, &envelope(), 5, &mut &b"%PDF"[..]).await.unwrap_err();
    assert!(matches!(refused, SendError::ShortAttachment { sent: 4, length: 5 }), "{refused}");

    let mut stream = Vec::new();
    let refused = write_with_attachment(&mut stream, &envelope(), 3, &mut &b"%PDF"[..]).await.unwrap_err();
    assert!(matches!(refused, SendError::LongAttachment { length: 3 }), "{refused}");
    let mut read = stream.as_slice();
    read_envelope(&mut read, ENVELOPE_LIMIT, &Limits::default()).await.unwrap();
    assert!(read_attachment(&mut read, &ContentRef::to(b"%PD"), ATTACHMENT_LIMIT, &mut Vec::new()).await.is_err());
}

/// Passes one message from `incoming` to `outgoing` as a relay that knows no operation does: it
/// reads no component, and passes the attachment on as its bytes arrive.
async fn relay<R, W>(incoming: &mut R, outgoing: &mut W) -> Result<(), Box<dyn std::error::Error>>
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin,
{
    let envelope = read_envelope(incoming, ENVELOPE_LIMIT, &Limits::default()).await?;
    match open_attachment(incoming, ATTACHMENT_LIMIT).await? {
        None => write(outgoing, &envelope).await?,
        Some(mut attachment) => {
            let length = attachment.length();
            write_with_attachment(outgoing, &envelope, length, &mut attachment).await?
        }
    }
    Ok(())
}

// Each hop carries at most a few bytes at a time, so every length and every part of the message
// arrives in pieces. The envelope holds a component its sender flagged must-understand, which the
// relay passes on without reading.
#[tokio::test]
async fn a_relay_that_knows_no_operation_passes_a_message_on_in_pieces() {
    let sent = Envelope::new((Label { name: "Order 1001".into(), asked_by: None }, Deadline { until: 7 })).unwrap();
    let document: Vec<u8> = (0..100_000u32).map(|index| index as u8).collect();
    for attachment in [None, Some(&b""[..]), Some(&document[..])] {
        let (mut sender, mut relay_in) = tokio::io::duplex(7);
        let (mut relay_out, mut receiver) = tokio::io::duplex(5);
        let send = async {
            match attachment {
                None => write(&mut sender, &sent).await.unwrap(),
                Some(mut bytes) => write_with_attachment(&mut sender, &sent, bytes.len() as u64, &mut bytes).await.unwrap(),
            }
        };
        let pass_on = async { relay(&mut relay_in, &mut relay_out).await.unwrap() };
        let receive = async {
            let received = read_envelope(&mut receiver, ENVELOPE_LIMIT, &Limits::default()).await.unwrap();
            assert_eq!(received.bytes(), sent.bytes());
            match attachment {
                None => read_end(&mut receiver).await.unwrap(),
                Some(bytes) => {
                    let mut spool = Vec::new();
                    read_attachment(&mut receiver, &ContentRef::to(bytes), ATTACHMENT_LIMIT, &mut spool).await.unwrap();
                    assert_eq!(spool, bytes);
                }
            }
        };
        tokio::join!(send, pass_on, receive);
    }
}

/// A source that delivers its declared bytes, then fails instead of confirming EOF.
struct FailsAtEnd<'a>(&'a [u8]);

impl AsyncRead for FailsAtEnd<'_> {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
        if self.0.is_empty() {
            Poll::Ready(Err(io::Error::other("the source failed at its end")))
        } else {
            Pin::new(&mut self.0).poll_read(cx, buf)
        }
    }
}

#[tokio::test]
async fn a_failed_attachment_source_leaves_no_complete_message_downstream() {
    for bytes in [&b""[..], &b"%PDF"[..]] {
        let mut outgoing = Vec::new();
        let refused = write_with_attachment(&mut outgoing, &envelope(), bytes.len() as u64, &mut FailsAtEnd(bytes)).await;
        assert!(matches!(refused, Err(SendError::Io(_))));
        // A slice ends cleanly, as the downstream stream could when the failed writer is dropped.
        let mut read = outgoing.as_slice();
        read_envelope(&mut read, ENVELOPE_LIMIT, &Limits::default()).await.unwrap();
        let refused = read_attachment(&mut read, &ContentRef::to(bytes), ATTACHMENT_LIMIT, &mut Vec::new()).await.unwrap_err();
        if bytes.is_empty() {
            assert!(matches!(refused, ReceiveError::Truncated), "{refused}");
        } else {
            assert!(
                matches!(refused, ReceiveError::ShortAttachment { received, expected }
                if received == bytes.len() as u64 - 1 && expected == bytes.len() as u64),
                "{refused}"
            );
        }
    }
}

#[tokio::test]
async fn a_relay_cannot_turn_trailing_bytes_into_a_valid_message() {
    for bytes in [&b""[..], &b"%PDF"[..]] {
        let invalid = message(&envelope(), &attachment(bytes.len() as u64, &[bytes, b"!"].concat()));
        let mut outgoing = Vec::new();
        assert!(relay(&mut invalid.as_slice(), &mut outgoing).await.is_err());
        let mut read = outgoing.as_slice();
        read_envelope(&mut read, ENVELOPE_LIMIT, &Limits::default()).await.unwrap();
        let refused = read_attachment(&mut read, &ContentRef::to(bytes), ATTACHMENT_LIMIT, &mut Vec::new()).await.unwrap_err();
        if bytes.is_empty() {
            assert!(matches!(refused, ReceiveError::Truncated), "{refused}");
        } else {
            assert!(
                matches!(refused, ReceiveError::ShortAttachment { received, expected }
                if received == bytes.len() as u64 - 1 && expected == bytes.len() as u64),
                "{refused}"
            );
        }
    }
}

#[tokio::test]
async fn an_empty_read_does_not_probe_eof_and_a_trailing_byte_failure_stays_failed() {
    for bytes in [&b""[..], &b"%PDF"[..]] {
        let follows = attachment(bytes.len() as u64, &[bytes, b"!"].concat());
        let mut stream = follows.as_slice();
        let mut attachment = open_attachment(&mut stream, ATTACHMENT_LIMIT).await.unwrap().unwrap();
        let mut payload = vec![0; bytes.len()];
        attachment.read_exact(&mut payload).await.unwrap();
        assert_eq!(payload, bytes);
        assert_eq!(attachment.read(&mut []).await.unwrap(), 0);
        for _ in 0..2 {
            assert_eq!(attachment.read(&mut [0]).await.unwrap_err().kind(), io::ErrorKind::InvalidData);
        }
    }
}
