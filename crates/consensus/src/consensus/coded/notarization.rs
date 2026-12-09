//! Committee size admitted by the coded consensus network and epoch engine.

/// Whether the committee fits the supported Reed–Solomon configuration.
/// The upper bound keeps the padded original-shard count plus recovery shards within 65536.
pub(crate) const fn supports_committee(participants: usize) -> bool {
    participants >= 4 && participants <= 49_153
}

#[cfg(test)]
#[path = "notarization/formal.rs"]
mod formal;
