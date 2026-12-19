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

//! Raw C ABI definitions shared between VirtualBox and its Rust components.
//!
//! This crate only declares types and constants. It contains no logic and
//! no `unsafe` code; safe wrappers live in higher-level crates.
//!
//! Each module names the C header it mirrors. When that header changes,
//! the matching module and its layout tests must change with it.

#![no_std]

pub mod err;
pub mod guestprop;
pub mod hgcm;
