/*
 * Copyright (C) 2026 the vRustBox contributors.
 * SPDX-License-Identifier: GPL-3.0-only
 */

//! Checks the Rust constants against the C headers in this source tree,
//! so a change in a header fails the tests instead of silently breaking
//! the ABI.

use std::path::PathBuf;

fn include_dir() -> PathBuf {
    // crates/vbox-sys -> src/VBox/Rust -> repository root.
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../../include")
}

/// Value of `#define NAME VALUE` in `header`, with simple C forms
/// (`(-2)`, `0x10`, `UINT32_C(..)`, `RT_BIT_32(n)`) evaluated.
fn define(header: &str, name: &str) -> i64 {
    let text = std::fs::read_to_string(include_dir().join(header)).expect(header);
    let line = text
        .lines()
        .find(|l| {
            let mut it = l.split_whitespace();
            it.next() == Some("#define") && it.next() == Some(name)
        })
        .unwrap_or_else(|| panic!("{name} not found in {header}"));
    let raw = line.split_whitespace().nth(2).unwrap();
    let mut v = raw
        .trim_start_matches('(')
        .trim_end_matches(')')
        .to_string();
    for wrapper in ["UINT32_C(", "RT_BIT_32("] {
        if let Some(rest) = v.strip_prefix(wrapper) {
            let n = parse(rest);
            return if wrapper == "RT_BIT_32(" { 1 << n } else { n };
        }
    }
    v.retain(|c| c != ' ');
    parse(&v)
}

fn parse(s: &str) -> i64 {
    let s = s.trim_end_matches(['U', 'u']);
    let (neg, s) = s.strip_prefix('-').map_or((false, s), |r| (true, r));
    let v = match s.strip_prefix("0x") {
        Some(h) => i64::from_str_radix(h, 16).unwrap(),
        None => s.parse().unwrap(),
    };
    if neg { -v } else { v }
}

macro_rules! check {
    ($header:literal, $module:path: $($name:ident),+ $(,)?) => {{
        use $module as m;
        $( assert_eq!(m::$name as i64, define($header, stringify!($name)), stringify!($name)); )+
    }};
}

#[test]
fn status_codes_match_iprt_and_vbox_headers() {
    check!("iprt/err.h", vbox_sys::err:
        VINF_SUCCESS, VERR_INVALID_PARAMETER, VERR_INVALID_POINTER, VERR_NO_MEMORY,
        VERR_PERMISSION_DENIED, VINF_PERMISSION_DENIED, VERR_VERSION_MISMATCH,
        VERR_NOT_IMPLEMENTED, VERR_NOT_SUPPORTED, VERR_INTERRUPTED, VERR_BUFFER_OVERFLOW,
        VERR_TOO_MUCH_DATA, VERR_PARSE_ERROR, VERR_CODE_POINT_ENDIAN_INDICATOR,
        VERR_CODE_POINT_SURROGATE, VERR_INVALID_UTF8_ENCODING, VERR_NOT_FOUND, VWRN_NOT_FOUND,
        VERR_OUT_OF_RESOURCES, VERR_ALREADY_EXISTS, VERR_INTERNAL_ERROR,
        VERR_UNEXPECTED_EXCEPTION, VERR_BUFFER_UNDERFLOW);
    check!("VBox/err.h", vbox_sys::err: VINF_HGCM_ASYNC_EXECUTE);
}

#[test]
fn hgcm_constants_match_hgcmsvc_h() {
    check!("VBox/hgcmsvc.h", vbox_sys::hgcm:
        VBOX_HGCM_SVC_VERSION_MAJOR, VBOX_HGCM_SVC_VERSION_MINOR,
        VBOX_HGCM_SVC_PARM_INVALID, VBOX_HGCM_SVC_PARM_32BIT, VBOX_HGCM_SVC_PARM_64BIT,
        VBOX_HGCM_SVC_PARM_PTR, VBOX_HGCM_SVC_PARM_PAGES,
        HGCM_CLIENT_CATEGORY_KERNEL, HGCM_CLIENT_CATEGORY_ROOT, HGCM_CLIENT_CATEGORY_USER,
        HGCM_CLIENT_CATEGORY_MAX);
}

#[test]
fn guest_property_constants_match_guestpropertysvc_h() {
    check!("VBox/HostServices/GuestPropertySvc.h", vbox_sys::guestprop:
        GUEST_PROP_MAX_NAME_LEN, GUEST_PROP_MAX_VALUE_LEN, GUEST_PROP_MAX_PROPS,
        GUEST_PROP_MAX_PATTERN_LEN, GUEST_PROP_MAX_GUEST_NOTIFICATIONS,
        GUEST_PROP_MAX_GUEST_CONCURRENT_WAITS,
        GUEST_PROP_F_TRANSIENT, GUEST_PROP_F_RDONLYGUEST, GUEST_PROP_F_RDONLYHOST,
        GUEST_PROP_F_TRANSRESET,
        GUEST_PROP_FN_HOST_SET_PROPS, GUEST_PROP_FN_HOST_GET_PROP, GUEST_PROP_FN_HOST_SET_PROP,
        GUEST_PROP_FN_HOST_SET_PROP_VALUE, GUEST_PROP_FN_HOST_DEL_PROP,
        GUEST_PROP_FN_HOST_ENUM_PROPS, GUEST_PROP_FN_HOST_SET_GLOBAL_FLAGS,
        GUEST_PROP_FN_GET_PROP, GUEST_PROP_FN_SET_PROP, GUEST_PROP_FN_SET_PROP_VALUE,
        GUEST_PROP_FN_DEL_PROP, GUEST_PROP_FN_ENUM_PROPS, GUEST_PROP_FN_GET_NOTIFICATION,
        GUESTPROPHOSTCALLBACKDATA_MAGIC);
}
