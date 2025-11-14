// Copyright 2024 Amazon.com, Inc. or its affiliates. All Rights Reserved.
// SPDX-License-Identifier: Apache-2.0

//! Configurations used for memory management operations.

use serde::{Deserialize, Serialize};
use crate::vstate::memory::GuestAddress;

/// Represents a memory page range specified by guest physical address and size.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryPageRange {
    /// Guest physical address (in bytes) where the range starts.
    pub guest_address: u64,
    /// Size of the range in bytes.
    pub size: usize,
}

/// Configuration for pinning memory pages.
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PinPagesConfig {
    /// List of memory page ranges to pin, specified as guest physical addresses.
    pub page_ranges: Vec<MemoryPageRange>,
}

impl From<PinPagesConfig> for Vec<(GuestAddress, usize)> {
    fn from(config: PinPagesConfig) -> Self {
        config
            .page_ranges
            .into_iter()
            .map(|range| (GuestAddress(range.guest_address), range.size))
            .collect()
    }
}

