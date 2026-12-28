//! Programs that let themselves be asked and steered by others, through COM: iTunes, PowerPoint.
use windows::core::{BSTR, GUID, HSTRING, PCWSTR};
use windows::Win32::System::Com::*;
use windows::Win32::System::Variant::VARIANT;

/// Reads a property or calls something, by its name.
pub unsafe fn call(d: &IDispatch, name: &str, how: DISPATCH_FLAGS, arg: Option<VARIANT>) -> Option<VARIANT> {
    unsafe {
        let n = HSTRING::from(name);
        let mut id = 0;
        d.GetIDsOfNames(&GUID::zeroed(), &PCWSTR(n.as_ptr()), 1, 0x400, &mut id).ok()?;
        let mut args: Vec<VARIANT> = arg.into_iter().collect();
        let mut put = -3; // the value that a property is set to has no name but this number
        let p = DISPPARAMS { rgvarg: args.as_mut_ptr(), cArgs: args.len() as u32, rgdispidNamedArgs: if how == DISPATCH_PROPERTYPUT { &mut put } else { std::ptr::null_mut() }, cNamedArgs: (how == DISPATCH_PROPERTYPUT) as u32 };
        let mut r = VARIANT::default();
        d.Invoke(id, &GUID::zeroed(), 0x400, how, &p, Some(&mut r), None, None).ok()?;
        Some(r)
    }
}
pub unsafe fn get(d: &IDispatch, name: &str) -> Option<VARIANT> {
    unsafe { call(d, name, DISPATCH_PROPERTYGET, None) }
}
pub unsafe fn number(d: &IDispatch, name: &str) -> i64 {
    unsafe { get(d, name).and_then(|v| i32::try_from(&v).ok()).unwrap_or(0) as i64 }
}
pub unsafe fn text(d: &IDispatch, name: &str) -> String {
    unsafe { get(d, name).and_then(|v| BSTR::try_from(&v).ok()).map(|b| b.to_string()).unwrap_or_default() }
}
