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

//! HGCM host service interface (`include/VBox/hgcmsvc.h`).
//!
//! `DECLCALLBACK` is the platform C calling convention on every supported
//! host (x86-64 Linux and Windows), so all callbacks are `extern "C"`.
//! Function pointers that the C side may leave NULL are `Option<...>`.

#![allow(non_camel_case_types, non_snake_case)]

use core::ffi::{c_char, c_void};

pub const VBOX_HGCM_SVC_VERSION_MAJOR: u32 = 0x000b;
pub const VBOX_HGCM_SVC_VERSION_MINOR: u32 = 0x0001;
pub const VBOX_HGCM_SVC_VERSION: u32 =
    (VBOX_HGCM_SVC_VERSION_MAJOR << 16) + VBOX_HGCM_SVC_VERSION_MINOR;

/// Name of the entry point every service DLL exports.
pub const VBOX_HGCM_SVCLOAD_NAME: &core::ffi::CStr = c"VBoxHGCMSvcLoad";

/// Opaque call handle (`struct VBOXHGCMCALLHANDLE_TYPEDEF *`).
#[repr(C)]
#[derive(Debug)]
pub struct VBOXHGCMCALLHANDLE_TYPEDEF {
    _opaque: [u8; 0],
}
pub type VBOXHGCMCALLHANDLE = *mut VBOXHGCMCALLHANDLE_TYPEDEF;

/// `PFNDBGFHANDLEREXT` (`include/VBox/vmm/dbgf.h`).
pub type PFNDBGFHANDLEREXT = Option<
    unsafe extern "C" fn(pvUser: *mut c_void, pHlp: *const DBGFINFOHLP, pszArgs: *const c_char),
>;

/// Leading part of `DBGFINFOHLP` (`include/VBox/vmm/dbgf.h`).
///
/// Only `pfnPrintf` is declared. Rust code receives this structure by
/// pointer and must never create or copy one of its own.
#[repr(C)]
#[derive(Debug)]
pub struct DBGFINFOHLP {
    pub pfnPrintf:
        Option<unsafe extern "C" fn(pHlp: *const DBGFINFOHLP, pszFormat: *const c_char, ...)>,
}

/// Placeholder for helper callbacks that take a `va_list`, which Rust
/// does not call. Only the pointer size matters for the layout.
pub type PFNVALISTCALLBACK = Option<unsafe extern "C" fn()>;

/// `VBOXHGCMSVCHELPERS`: callbacks HGCM offers to a service.
#[repr(C)]
#[derive(Debug)]
pub struct VBOXHGCMSVCHELPERS {
    pub pfnCallComplete:
        Option<unsafe extern "C" fn(callHandle: VBOXHGCMCALLHANDLE, vrc: i32) -> i32>,
    pub pvInstance: *mut c_void,
    pub pfnDisconnectClient:
        Option<unsafe extern "C" fn(pvInstance: *mut c_void, idClient: u32) -> i32>,
    pub pfnIsCallRestored: Option<unsafe extern "C" fn(callHandle: VBOXHGCMCALLHANDLE) -> bool>,
    pub pfnIsCallCancelled: Option<unsafe extern "C" fn(callHandle: VBOXHGCMCALLHANDLE) -> bool>,
    pub pfnStamRegisterV: PFNVALISTCALLBACK,
    pub pfnStamDeregisterV: PFNVALISTCALLBACK,
    pub pfnInfoRegister: Option<
        unsafe extern "C" fn(
            pvInstance: *mut c_void,
            pszName: *const c_char,
            pszDesc: *const c_char,
            pfnHandler: PFNDBGFHANDLEREXT,
            pvUser: *mut c_void,
        ) -> i32,
    >,
    pub pfnInfoDeregister:
        Option<unsafe extern "C" fn(pvInstance: *mut c_void, pszName: *const c_char) -> i32>,
    pub pfnGetRequestor: Option<unsafe extern "C" fn(hCall: VBOXHGCMCALLHANDLE) -> u32>,
    pub pfnGetVMMDevSessionId: Option<unsafe extern "C" fn(pvInstance: *mut c_void) -> u64>,
}

pub const VBOX_HGCM_SVC_PARM_INVALID: u32 = 0;
pub const VBOX_HGCM_SVC_PARM_32BIT: u32 = 1;
pub const VBOX_HGCM_SVC_PARM_64BIT: u32 = 2;
pub const VBOX_HGCM_SVC_PARM_PTR: u32 = 3;
pub const VBOX_HGCM_SVC_PARM_PAGES: u32 = 4;

/// `VBOXHGCMSVCPARMPAGES`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct VBOXHGCMSVCPARMPAGES {
    pub cb: u32,
    pub cPages: u16,
    pub u16Padding: u16,
    pub papvPages: *mut *mut c_void,
}

/// Pointer member of the parameter union.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct VBOXHGCMSVCPARM_POINTER {
    pub size: u32,
    pub addr: *mut c_void,
}

/// Value union of `VBOXHGCMSVCPARM`.
#[repr(C)]
#[derive(Clone, Copy)]
pub union VBOXHGCMSVCPARM_U {
    pub uint32: u32,
    pub uint64: u64,
    pub pointer: VBOXHGCMSVCPARM_POINTER,
    pub Pages: VBOXHGCMSVCPARMPAGES,
}

impl core::fmt::Debug for VBOXHGCMSVCPARM_U {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("VBOXHGCMSVCPARM_U { .. }")
    }
}

/// `VBOXHGCMSVCPARM`: one call parameter. `type_` holds a
/// `VBOX_HGCM_SVC_PARM_*` value and selects the union member.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct VBOXHGCMSVCPARM {
    pub type_: u32,
    pub u: VBOXHGCMSVCPARM_U,
}

/// `FNHGCMSVCEXT`: service extension callback registered by the host.
pub type PFNHGCMSVCEXT = Option<
    unsafe extern "C" fn(
        pvExtension: *mut c_void,
        u32Function: u32,
        pvParm: *mut c_void,
        cbParms: u32,
    ) -> i32,
>;

/// `HGCMNOTIFYEVENT` values. Kept as plain integers because the C side
/// may pass any value, and an out-of-range Rust enum would be undefined
/// behaviour.
pub type HGCMNOTIFYEVENT = u32;
pub const HGCMNOTIFYEVENT_INVALID: HGCMNOTIFYEVENT = 0;
pub const HGCMNOTIFYEVENT_POWER_ON: HGCMNOTIFYEVENT = 1;
pub const HGCMNOTIFYEVENT_RESUME: HGCMNOTIFYEVENT = 2;
pub const HGCMNOTIFYEVENT_SUSPEND: HGCMNOTIFYEVENT = 3;
pub const HGCMNOTIFYEVENT_RESET: HGCMNOTIFYEVENT = 4;
pub const HGCMNOTIFYEVENT_POWER_OFF: HGCMNOTIFYEVENT = 5;

pub const HGCM_CLIENT_CATEGORY_KERNEL: u32 = 0;
pub const HGCM_CLIENT_CATEGORY_ROOT: u32 = 1;
pub const HGCM_CLIENT_CATEGORY_USER: u32 = 2;
pub const HGCM_CLIENT_CATEGORY_MAX: usize = 3;

/// Opaque saved-state handle (`PSSMHANDLE`).
pub type PSSMHANDLE = *mut c_void;
/// Opaque VMM function table (`PCVMMR3VTABLE`).
pub type PCVMMR3VTABLE = *const c_void;

/// `VBOXHGCMSVCFNTABLE`: filled partly by HGCM, partly by the service
/// in its `VBoxHGCMSvcLoad` entry point.
#[repr(C)]
#[derive(Debug)]
pub struct VBOXHGCMSVCFNTABLE {
    // Filled by HGCM.
    pub cbSize: u32,
    pub u32Version: u32,
    pub pHelpers: *mut VBOXHGCMSVCHELPERS,
    // Filled by the service.
    pub cbClient: u32,
    pub acMaxClients: [u32; HGCM_CLIENT_CATEGORY_MAX],
    pub acMaxCallsPerClient: [u32; HGCM_CLIENT_CATEGORY_MAX],
    pub idxLegacyClientCategory: u32,
    pub pfnUnload: Option<unsafe extern "C" fn(pvService: *mut c_void) -> i32>,
    pub pfnConnect: Option<
        unsafe extern "C" fn(
            pvService: *mut c_void,
            u32ClientID: u32,
            pvClient: *mut c_void,
            fRequestor: u32,
            fRestoring: bool,
        ) -> i32,
    >,
    pub pfnDisconnect: Option<
        unsafe extern "C" fn(
            pvService: *mut c_void,
            u32ClientID: u32,
            pvClient: *mut c_void,
        ) -> i32,
    >,
    pub pfnCall: Option<
        unsafe extern "C" fn(
            pvService: *mut c_void,
            callHandle: VBOXHGCMCALLHANDLE,
            u32ClientID: u32,
            pvClient: *mut c_void,
            function: u32,
            cParms: u32,
            paParms: *mut VBOXHGCMSVCPARM,
            tsArrival: u64,
        ),
    >,
    pub pfnCancelled:
        Option<unsafe extern "C" fn(pvService: *mut c_void, idClient: u32, pvClient: *mut c_void)>,
    pub pfnHostCall: Option<
        unsafe extern "C" fn(
            pvService: *mut c_void,
            function: u32,
            cParms: u32,
            paParms: *mut VBOXHGCMSVCPARM,
        ) -> i32,
    >,
    pub pfnSaveState: Option<
        unsafe extern "C" fn(
            pvService: *mut c_void,
            u32ClientID: u32,
            pvClient: *mut c_void,
            pSSM: PSSMHANDLE,
            pVMM: PCVMMR3VTABLE,
        ) -> i32,
    >,
    pub pfnLoadState: Option<
        unsafe extern "C" fn(
            pvService: *mut c_void,
            u32ClientID: u32,
            pvClient: *mut c_void,
            pSSM: PSSMHANDLE,
            pVMM: PCVMMR3VTABLE,
            uVersion: u32,
        ) -> i32,
    >,
    pub pfnRegisterExtension: Option<
        unsafe extern "C" fn(
            pvService: *mut c_void,
            pfnExtension: PFNHGCMSVCEXT,
            pvExtension: *mut c_void,
        ) -> i32,
    >,
    pub pfnNotify: Option<unsafe extern "C" fn(pvService: *mut c_void, enmEvent: HGCMNOTIFYEVENT)>,
    pub pvService: *mut c_void,
}

/// `FNVBOXHGCMSVCLOAD`.
pub type PFNVBOXHGCMSVCLOAD = Option<unsafe extern "C" fn(ptable: *mut VBOXHGCMSVCFNTABLE) -> i32>;

// Layout checks against the C definitions on 64-bit hosts. A mismatch
// fails the build instead of corrupting memory at run time.
#[cfg(target_pointer_width = "64")]
const _: () = {
    use core::mem::{align_of, offset_of, size_of};
    assert!(size_of::<VBOXHGCMSVCPARM>() == 24);
    assert!(align_of::<VBOXHGCMSVCPARM>() == 8);
    assert!(offset_of!(VBOXHGCMSVCPARM, u) == 8);
    assert!(size_of::<VBOXHGCMSVCHELPERS>() == 11 * 8);
    assert!(offset_of!(VBOXHGCMSVCFNTABLE, pHelpers) == 8);
    assert!(offset_of!(VBOXHGCMSVCFNTABLE, cbClient) == 16);
    assert!(offset_of!(VBOXHGCMSVCFNTABLE, acMaxClients) == 20);
    assert!(offset_of!(VBOXHGCMSVCFNTABLE, acMaxCallsPerClient) == 32);
    assert!(offset_of!(VBOXHGCMSVCFNTABLE, idxLegacyClientCategory) == 44);
    assert!(offset_of!(VBOXHGCMSVCFNTABLE, pfnUnload) == 48);
    assert!(offset_of!(VBOXHGCMSVCFNTABLE, pvService) == 48 + 10 * 8);
    assert!(size_of::<VBOXHGCMSVCFNTABLE>() == 48 + 11 * 8);
};
