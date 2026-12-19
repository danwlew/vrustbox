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

//! IPRT and VBox status codes (`include/iprt/err.h`, `include/VBox/err.h`).
//!
//! Only the codes used by Rust components are listed. Add codes on demand,
//! copying the value from the header.

pub const VINF_SUCCESS: i32 = 0;
pub const VERR_INVALID_PARAMETER: i32 = -2;
pub const VERR_INVALID_POINTER: i32 = -6;
pub const VERR_NO_MEMORY: i32 = -8;
pub const VERR_PERMISSION_DENIED: i32 = -10;
pub const VINF_PERMISSION_DENIED: i32 = 10;
pub const VERR_VERSION_MISMATCH: i32 = -11;
pub const VERR_NOT_IMPLEMENTED: i32 = -12;
pub const VERR_NOT_SUPPORTED: i32 = -37;
pub const VERR_INTERRUPTED: i32 = -39;
pub const VERR_BUFFER_OVERFLOW: i32 = -41;
pub const VERR_TOO_MUCH_DATA: i32 = -42;
pub const VERR_PARSE_ERROR: i32 = -53;
pub const VERR_CODE_POINT_ENDIAN_INDICATOR: i32 = -59;
pub const VERR_CODE_POINT_SURROGATE: i32 = -60;
pub const VERR_INVALID_UTF8_ENCODING: i32 = -61;
pub const VERR_NOT_FOUND: i32 = -78;
pub const VWRN_NOT_FOUND: i32 = 78;
pub const VERR_OUT_OF_RESOURCES: i32 = -80;
pub const VERR_ALREADY_EXISTS: i32 = -105;
pub const VERR_INTERNAL_ERROR: i32 = -225;
pub const VINF_HGCM_ASYNC_EXECUTE: i32 = 2903;
pub const VERR_UNEXPECTED_EXCEPTION: i32 = -22400;
pub const VERR_BUFFER_UNDERFLOW: i32 = -22401;

/// `RT_SUCCESS()`: informational and warning codes count as success.
#[inline]
pub const fn rt_success(rc: i32) -> bool {
    rc >= 0
}

/// `RT_FAILURE()`.
#[inline]
pub const fn rt_failure(rc: i32) -> bool {
    rc < 0
}
