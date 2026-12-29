//! Call-site redirects: a `call rel32` in the game's code pointed at our function instead. Each
//! site's bytes are checked against the stock call first; a site that differs is left alone and
//! logged.
//!
//! A 32-bit displacement reaches 2 GB. Linked into the exe (the patcher) our code is in the image;
//! as a DLL beside the game (the installer's stand-in) the host's loader may put it farther away,
//! so a branch that can't reach goes through a jump stub inside the game image ([`reach`]).

use core::sync::atomic::{AtomicUsize, Ordering};

use crate::lock::Lock;
use crate::{log, win};

/// Stubs written so far: (target, stub address).
static STUBS: Lock<[(usize, usize); 64]> = Lock::new([(0, 0); 64]);
/// Where the search for padding goes on from (an entry of the game's function table).
static CURSOR: AtomicUsize = AtomicUsize::new(0);

/// An address a `call` / `jmp rel32` at `at` (in the game image at `base`) can use to reach `to`:
/// `to` itself when it's within 2 GB, else a 14-byte `jmp [rip+0]; dq to` written into padding of
/// the game's code, one per target. None if no padding is left (64 stubs) or it can't be written.
///
/// Padding is found with the game's function table (the exception directory): the bytes from one
/// function's end to the next one's start, all `int3`, never run. A run of `0xCC` found by looking
/// alone can begin with an instruction's last byte (`jmp short` back 0x34 is `EB CC`); the table
/// says where each function ends.
pub unsafe fn reach(base: usize, at: usize, to: usize) -> Option<usize> {
    if !cfg!(feature = "force-stubs") && i32::try_from(to as i64 - (at as i64 + 5)).is_ok() {
        return Some(to);
    }
    let mut stubs = STUBS.lock();
    if let Some(&(_, stub)) = stubs.iter().find(|&&(t, s)| t == to && s != 0) {
        return Some(stub);
    }
    let slot = stubs.iter().position(|&(_, s)| s == 0)?;
    let (table, count) = function_table(base)?;
    let entry = |i: usize| {
        let e = table + 12 * i;
        (((e as *const u32).read_unaligned() as usize), (((e + 4) as *const u32).read_unaligned() as usize))
    };
    let mut i = CURSOR.load(Ordering::Relaxed);
    let stub = loop {
        if i + 1 >= count {
            return None;
        }
        let (_, end) = entry(i);
        let (next, _) = entry(i + 1);
        i += 1;
        if next >= end + 14 && core::slice::from_raw_parts((base + end) as *const u8, next - end).iter().all(|&b| b == 0xCC) {
            break base + end;
        }
    };
    CURSOR.store(i, Ordering::Relaxed);
    let mut bytes = [0xCCu8; 14];
    bytes[..6].copy_from_slice(&[0xFF, 0x25, 0, 0, 0, 0]);
    bytes[6..14].copy_from_slice(&(to as u64).to_le_bytes());
    if !write(stub, &bytes) {
        return None;
    }
    stubs[slot] = (to, stub);
    log::line(format_args!("hook: {to:#x} is out of a call's reach; through a jump at {stub:#x} in the game's code"));
    Some(stub)
}

/// The game's function table (exception directory: 12-byte entries of begin, end, unwind RVAs,
/// sorted by begin), from the mapped headers: its address and entry count.
unsafe fn function_table(base: usize) -> Option<(usize, usize)> {
    let nt = base + ((base + 0x3C) as *const u32).read_unaligned() as usize;
    let dir = nt + 0x18 + 112 + 8 * 3;
    let rva = (dir as *const u32).read_unaligned() as usize;
    let size = ((dir + 4) as *const u32).read_unaligned() as usize;
    (rva != 0 && size >= 24).then_some((base + rva, size / 12))
}

/// Writes `bytes` at `at` in the game's image (made writable for it) and flushes it: code, or a
/// read-only table such as a vtable slot.
pub unsafe fn write(at: usize, bytes: &[u8]) -> bool {
    let vp = win::VIRTUAL_PROTECT.get();
    if vp == 0 {
        return false;
    }
    let protect: extern "system" fn(usize, usize, u32, *mut u32) -> i32 = core::mem::transmute(vp);
    let mut old = 0u32;
    if protect(at, bytes.len(), PAGE_EXECUTE_READWRITE, &mut old) == 0 {
        return false;
    }
    core::ptr::copy_nonoverlapping(bytes.as_ptr(), at as *mut u8, bytes.len());
    let mut unused = 0u32;
    protect(at, bytes.len(), old, &mut unused);
    let (fic, gcp) = (win::FLUSH_INSTRUCTION_CACHE.get(), win::GET_CURRENT_PROCESS.get());
    if fic != 0 && gcp != 0 {
        let process: extern "system" fn() -> usize = core::mem::transmute(gcp);
        let flush: extern "system" fn(usize, usize, usize) -> i32 = core::mem::transmute(fic);
        flush(process(), at, bytes.len());
    }
    true
}

const PAGE_EXECUTE_READWRITE: u32 = 0x40;

/// The stock `call rel32` at `site` (RVA) calling `target` (RVA)?
unsafe fn is_call_to(base: usize, site: u32, target: u32) -> bool {
    let at = base + site as usize;
    let op = (at as *const u8).read();
    let rel = ((at + 1) as *const i32).read_unaligned();
    op == 0xE8 && (at as i64 + 5 + i64::from(rel)) as usize == base + target as usize
}

/// Points the call at `site` (RVA) to `to` (an address in this image). Returns whether it did.
pub unsafe fn redirect(base: usize, site: u32, target: u32, to: usize) -> bool {
    if !is_call_to(base, site, target) {
        log::line(format_args!("hook: site {:#x} is not the stock call to {:#x}; left alone", 0x1_4000_0000u64 + u64::from(site), 0x1_4000_0000u64 + u64::from(target)));
        return false;
    }
    let at = base + site as usize;
    let Some(to) = reach(base, at, to) else {
        log::line(format_args!("hook: {to:#x} is out of reach of site {:#x} and no jump stub could be placed; left alone", 0x1_4000_0000u64 + u64::from(site)));
        return false;
    };
    let rel = (to as i64 - (at as i64 + 5)) as i32;
    let vp = win::VIRTUAL_PROTECT.get();
    if vp == 0 {
        log::line(format_args!("hook: no VirtualProtect; site {:#x} left alone", 0x1_4000_0000u64 + u64::from(site)));
        return false;
    }
    let protect: extern "system" fn(usize, usize, u32, *mut u32) -> i32 = core::mem::transmute(vp);
    let mut old = 0u32;
    if protect(at, 5, PAGE_EXECUTE_READWRITE, &mut old) == 0 {
        log::line(format_args!("hook: VirtualProtect refused site {:#x}", 0x1_4000_0000u64 + u64::from(site)));
        return false;
    }
    ((at + 1) as *mut i32).write_unaligned(rel);
    let mut unused = 0u32;
    protect(at, 5, old, &mut unused);
    let (fic, gcp) = (win::FLUSH_INSTRUCTION_CACHE.get(), win::GET_CURRENT_PROCESS.get());
    if fic != 0 && gcp != 0 {
        let process: extern "system" fn() -> usize = core::mem::transmute(gcp);
        let flush: extern "system" fn(usize, usize, usize) -> i32 = core::mem::transmute(fic);
        flush(process(), at, 5);
    }
    true
}

/// The code of a detour that changes nothing: the function's copied `head`, then `jmp [rip+0]; dq`
/// to the rest of it.
fn pass_through_code(entry: usize, head: &[u8]) -> Option<[u8; 32]> {
    if head.len() < 5 || head.len() + 14 > 32 {
        return None;
    }
    let mut code = [0xCCu8; 32];
    let jmp = head.len();
    code[..jmp].copy_from_slice(head);
    code[jmp..jmp + 6].copy_from_slice(&[0xFF, 0x25, 0, 0, 0, 0]);
    code[jmp + 6..jmp + 14].copy_from_slice(&((entry + jmp) as u64).to_le_bytes());
    Some(code)
}

/// Turns the function at `at` (RVA) into a jump to a copy of its first instructions and back: it does
/// what it did, but its first bytes are no longer the stock ones. For a host that looks there to see
/// whether a mod has the controls. `head`: its first whole instructions, 5 bytes or more, none of
/// them position-dependent; checked first.
///
/// # Safety
/// `base` is the mapped supported image and the function isn't running.
pub unsafe fn mark(base: usize, at: u32, head: &[u8]) -> Result<(), &'static str> {
    let entry = base + at as usize;
    let Some(code) = pass_through_code(entry, head) else { return Err("the copied code doesn't fit") };
    if core::slice::from_raw_parts(entry as *const u8, head.len()) != head {
        return Err("the function isn't the stock one");
    }
    let (alloc, protect) = (win::VIRTUAL_ALLOC.get(), win::VIRTUAL_PROTECT.get());
    if alloc == 0 || protect == 0 {
        return Err("no VirtualAlloc / VirtualProtect");
    }
    let valloc: extern "system" fn(usize, usize, u32, u32) -> usize = core::mem::transmute(alloc);
    // Read-write, then execute-read. Never freed: the game may be inside it.
    let p = valloc(0, 4096, 0x3000, 0x04);
    if p == 0 {
        return Err("VirtualAlloc failed");
    }
    core::ptr::copy_nonoverlapping(code.as_ptr(), p as *mut u8, code.len());
    let vprotect: extern "system" fn(usize, usize, u32, *mut u32) -> i32 = core::mem::transmute(protect);
    let mut old = 0u32;
    if vprotect(p, 4096, 0x20, &mut old) == 0 {
        return Err("VirtualProtect refused the page");
    }
    let (fic, gcp) = (win::FLUSH_INSTRUCTION_CACHE.get(), win::GET_CURRENT_PROCESS.get());
    if fic != 0 && gcp != 0 {
        let process: extern "system" fn() -> usize = core::mem::transmute(gcp);
        let flush: extern "system" fn(usize, usize, usize) -> i32 = core::mem::transmute(fic);
        flush(process(), p, code.len());
    }
    match reach(base, entry, p) {
        Some(to) if crate::hooks::write_branch(entry, to, 0xE9) => Ok(()),
        _ => Err("the function couldn't be changed"),
    }
}

#[cfg(test)]
mod mark_tests {
    use super::pass_through_code;

    #[test]
    fn the_copied_code_goes_on_in_the_function() {
        let head = [0x56, 0x57, 0x48, 0x83, 0xEC, 0x48];
        let code = pass_through_code(0x1_4223_2FF0, &head).unwrap();
        assert_eq!(code[..6], head);
        assert_eq!(code[6..12], [0xFF, 0x25, 0, 0, 0, 0]);
        assert_eq!(code[12..20], 0x1_4223_2FF6u64.to_le_bytes());
        assert!(pass_through_code(0, &head[..4]).is_none(), "no room for the jump");
        assert!(pass_through_code(0, &[0x90; 19]).is_none());
    }
}
