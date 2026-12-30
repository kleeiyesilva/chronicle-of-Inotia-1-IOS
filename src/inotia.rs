/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! Switch for workarounds that must only apply to Chronicles of Inotia.

use std::sync::atomic::{AtomicBool, Ordering};

const BUNDLE_ID: &str = "com.com2us.feanor2";

static ACTIVE: AtomicBool = AtomicBool::new(false);

/// Call when an app is loaded.
pub fn set_app(bundle_identifier: &str) {
    ACTIVE.store(bundle_identifier == BUNDLE_ID, Ordering::Relaxed);
}

pub fn is_active() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}
