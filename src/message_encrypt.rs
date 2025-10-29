//! NOTE: This file is for encrypting/decrypting UDP messages
//!       The data used here should NEVER be treated as trustworthy.
//!       The only reason for encrypting this data is to make it harder to fake messages.
//!       All the systems using these messages should do so for ephemeral data which is later verified through TLS 1.3 protected TCP streams.
//!       For example, when players have tokens on a map and are dragging them around, we use the UDP streams to keep users up to date without the overhead of TCP.
//!       However, when players actually move their tokens, the server is sent a more secure message which actually updates the backend data.
//!         (just for an implementation note and a consideration, UDP doesn't have sequence numbers so it often makes sense to transmit a timestamp with messages to prevent the use of stale information).
//!         (another implementation note for this one, clients should make sure to not set local token positions if the udp stream has newer information than what the tcp message stream is telling them).
//!
//! Due to the ephemeral nature of the data transferred over UDP streams, it might make sense to run multiple reader threads for UDP messages which will read a single message and release the socket back to the worker pool.
//!     This would improve message processing time as we then only have to read a message and not process it before the next message.

use aes_gcm::aead::OsRng;
use aes_gcm::aes::Aes256;
use aes_gcm::{Aes256Gcm, Key, KeyInit};

pub struct UserSession {
    key: Key<Aes256>,
}

impl UserSession {
    pub fn new() -> Self {
        Self {
            key: Aes256Gcm::generate_key(OsRng),
        }
    }
}
