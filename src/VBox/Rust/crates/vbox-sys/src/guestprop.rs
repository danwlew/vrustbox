/*
 * Copyright (C) 2026 the vRustBox contributors.
 *
 * The definitions in this file mirror VirtualBox C headers,
 * Copyright (C) 2006-2026 Oracle and/or its affiliates.
 *
 * This program is free software; you can redistribute it and/or
 * modify it under the terms of the GNU General Public License
 * as published by the Free Software Foundation, in version 3 of the
 * License.
 *
 * This program is distributed in the hope that it will be useful, but
 * WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
 * General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program; if not, see <https://www.gnu.org/licenses>.
 *
 * SPDX-License-Identifier: GPL-3.0-only
 */

//! Guest property service protocol (`include/VBox/HostServices/GuestPropertySvc.h`).

#![allow(non_camel_case_types, non_snake_case)]

use core::ffi::c_char;

/// Maximum size of a property name, terminator included.
pub const GUEST_PROP_MAX_NAME_LEN: usize = 64;
/// Maximum size of a property value, terminator included.
pub const GUEST_PROP_MAX_VALUE_LEN: usize = 1024;
/// Maximum number of properties per guest.
pub const GUEST_PROP_MAX_PROPS: usize = 256;
/// Maximum size of enumeration patterns, terminators included.
pub const GUEST_PROP_MAX_PATTERN_LEN: usize = 1024;
/// Number of changes remembered for guest notifications.
pub const GUEST_PROP_MAX_GUEST_NOTIFICATIONS: usize = 256;
/// Maximum number of pending waits per client.
pub const GUEST_PROP_MAX_GUEST_CONCURRENT_WAITS: u32 = 16;
/// `sizeof("TRANSIENT, RDONLYGUEST, TRANSRESET")`.
pub const GUEST_PROP_MAX_FLAGS_LEN: usize = 35;

pub const GUEST_PROP_F_NILFLAG: u32 = 0;
pub const GUEST_PROP_F_TRANSIENT: u32 = 1 << 1;
pub const GUEST_PROP_F_RDONLYGUEST: u32 = 1 << 2;
pub const GUEST_PROP_F_RDONLYHOST: u32 = 1 << 3;
pub const GUEST_PROP_F_TRANSRESET: u32 = 1 << 4;
pub const GUEST_PROP_F_READONLY: u32 = GUEST_PROP_F_RDONLYGUEST | GUEST_PROP_F_RDONLYHOST;
pub const GUEST_PROP_F_ALLFLAGS: u32 =
    GUEST_PROP_F_TRANSIENT | GUEST_PROP_F_READONLY | GUEST_PROP_F_TRANSRESET;

// Functions callable by the host.
pub const GUEST_PROP_FN_HOST_SET_PROPS: u32 = 1;
pub const GUEST_PROP_FN_HOST_GET_PROP: u32 = 2;
pub const GUEST_PROP_FN_HOST_SET_PROP: u32 = 3;
pub const GUEST_PROP_FN_HOST_SET_PROP_VALUE: u32 = 4;
pub const GUEST_PROP_FN_HOST_DEL_PROP: u32 = 5;
pub const GUEST_PROP_FN_HOST_ENUM_PROPS: u32 = 6;
pub const GUEST_PROP_FN_HOST_SET_GLOBAL_FLAGS: u32 = 7;

// Functions callable by the guest.
pub const GUEST_PROP_FN_GET_PROP: u32 = 1;
pub const GUEST_PROP_FN_SET_PROP: u32 = 2;
pub const GUEST_PROP_FN_SET_PROP_VALUE: u32 = 3;
pub const GUEST_PROP_FN_DEL_PROP: u32 = 4;
pub const GUEST_PROP_FN_ENUM_PROPS: u32 = 5;
pub const GUEST_PROP_FN_GET_NOTIFICATION: u32 = 6;

/// Magic value of [`GUESTPROPHOSTCALLBACKDATA::u32Magic`].
pub const GUESTPROPHOSTCALLBACKDATA_MAGIC: u32 = 0x69c8_7a78;

/// Data passed to the host extension callback on every property change.
#[repr(C)]
#[derive(Debug)]
pub struct GUESTPROPHOSTCALLBACKDATA {
    pub u32Magic: u32,
    pub pcszName: *const c_char,
    /// NULL when the property was deleted.
    pub pcszValue: *const c_char,
    pub u64Timestamp: u64,
    pub pcszFlags: *const c_char,
}

#[cfg(target_pointer_width = "64")]
const _: () = {
    use core::mem::{offset_of, size_of};
    assert!(offset_of!(GUESTPROPHOSTCALLBACKDATA, pcszName) == 8);
    assert!(offset_of!(GUESTPROPHOSTCALLBACKDATA, u64Timestamp) == 24);
    assert!(size_of::<GUESTPROPHOSTCALLBACKDATA>() == 40);
};

const _: () = assert!(GUEST_PROP_MAX_FLAGS_LEN == "TRANSIENT, RDONLYGUEST, TRANSRESET".len() + 1);
