// Copyright (c) 2026 Metrum AI, Inc. All rights reserved.

//! Serialize NVML handle acquisition and queries with GPM sampling.

use super::nvml_handle::{SharedNvmlError, shared_nvml};
use nvml_wrapper::Nvml;
use std::sync::{Arc, Mutex};

static API_LOCK: Mutex<()> = Mutex::new(());

pub(crate) fn serialized<T>(query: impl FnOnce() -> T) -> T {
    let _guard = API_LOCK.lock().unwrap_or_else(|error| error.into_inner());
    query()
}

pub(crate) fn with_shared_nvml<T>(
    query: impl FnOnce(&Arc<Nvml>) -> T,
) -> Result<T, SharedNvmlError> {
    serialized(|| shared_nvml().map(|handle| query(&handle)))
}
