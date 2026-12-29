//! The controller for a host that reads it with code of its own (the `os-keys` feature: the ASI).
//! vodka-continued's Native renderer replaces the game's controller read (0x1407A4150) with its own
//! and calls the game's four write functions from there, so the calls the plug-in redirects inside
//! the stock read (hooks.rs, `pad_sites`) never run: no controller was ever seen, and `host_pad =
//! auto` never handed it the game. Here the four functions themselves lead to the plug-in, whoever
//! calls them. The stock code goes on through a copy of its first instructions and a jump back.

/// The first whole instructions (5 bytes or more, none position-dependent) of the functions, in the
/// order of `hooks::Writer`: button, trigger, left stick, right stick.
pub const HEADS: [&[u8]; 4] = [
    &[0xB8, 0x01, 0x00, 0x00, 0x00],
    &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28],
    &[0x56, 0x48, 0x83, 0xEC, 0x60],
    &[0x56, 0x48, 0x83, 0xEC, 0x60],
];
/// The bytes after them, checked too.
pub const NEXT: [&[u8]; 4] = [
    &[0xC4, 0xE2, 0x69, 0xF7, 0xC0, 0x45, 0x85, 0xC0],
    &[0xC5, 0xF8, 0x28, 0xC2, 0xC5, 0xFA, 0x10, 0x54],
    &[0xC5, 0x78, 0x29, 0x44, 0x24, 0x50, 0xC5, 0xF8],
    &[0xC5, 0x78, 0x29, 0x44, 0x24, 0x50, 0xC5, 0xF8],
];
const SLOT: usize = 32;

/// The page's code: each function's copied head, then `jmp [rip+0]; dq` to the rest of it.
pub fn page(entries: [usize; 4]) -> [u8; 4 * SLOT] {
    let mut p = [0xCCu8; 4 * SLOT];
    for (i, head) in HEADS.iter().enumerate() {
        let at = i * SLOT;
        let jmp = at + head.len();
        p[at..jmp].copy_from_slice(head);
        p[jmp..jmp + 6].copy_from_slice(&[0xFF, 0x25, 0, 0, 0, 0]);
        p[jmp + 6..jmp + 14].copy_from_slice(&((entries[i] + head.len()) as u64).to_le_bytes());
    }
    p
}

/// Leads the functions at `rvas` to `to`. Returns where the stock code is reached now. Nothing is
/// written unless all four are the supported build's; if a write is refused, the ones before it are
/// put back.
///
/// # Safety
/// `base` is the mapped supported image, before its input runs; `to` are functions of the same
/// signatures that call the stock code only through the returned addresses, which are published by
/// `publish` before the first entry is changed.
#[cfg(feature = "os-keys")]
pub unsafe fn install(base: usize, size: usize, rvas: [u32; 4], to: [usize; 4], publish: impl Fn([usize; 4])) -> Result<(), &'static str> {
    use truekeys_host as host;
    let entries = rvas.map(|r| base + r as usize);
    for i in 0..4 {
        let n = HEADS[i].len();
        if rvas[i] as usize + n + NEXT[i].len() > size
            || core::slice::from_raw_parts(entries[i] as *const u8, n) != HEADS[i]
            || core::slice::from_raw_parts((entries[i] + n) as *const u8, NEXT[i].len()) != NEXT[i]
        {
            return Err("a controller function isn't the supported build's");
        }
    }
    let (alloc, protect) = (host::win::VIRTUAL_ALLOC.get(), host::win::VIRTUAL_PROTECT.get());
    if alloc == 0 || protect == 0 {
        return Err("no VirtualAlloc / VirtualProtect");
    }
    let valloc: extern "system" fn(usize, usize, u32, u32) -> usize = core::mem::transmute(alloc);
    // Read-write, then execute-read. Never freed: the game may be inside it.
    let p = valloc(0, 4096, 0x3000, 0x04);
    if p == 0 {
        return Err("VirtualAlloc failed");
    }
    let code = page(entries);
    core::ptr::copy_nonoverlapping(code.as_ptr(), p as *mut u8, code.len());
    let vprotect: extern "system" fn(usize, usize, u32, *mut u32) -> i32 = core::mem::transmute(protect);
    let mut old = 0u32;
    if vprotect(p, 4096, 0x20, &mut old) == 0 {
        return Err("VirtualProtect refused the page");
    }
    let (fic, gcp) = (host::win::FLUSH_INSTRUCTION_CACHE.get(), host::win::GET_CURRENT_PROCESS.get());
    if fic != 0 && gcp != 0 {
        let process: extern "system" fn() -> usize = core::mem::transmute(gcp);
        let flush: extern "system" fn(usize, usize, usize) -> i32 = core::mem::transmute(fic);
        flush(process(), p, code.len());
    }
    publish(core::array::from_fn(|i| p + i * SLOT));
    for i in 0..4 {
        let done = host::hook::reach(base, entries[i], to[i]).is_some_and(|t| host::hooks::write_branch(entries[i], t, 0xE9));
        if !done {
            for j in 0..i {
                host::hook::write(entries[j], &HEADS[j][..5]);
            }
            return Err("a controller function couldn't be changed");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_copied_heads_go_on_where_they_end() {
        let entries = [0x1_4439_EEB0usize, 0x1_4439_EEF0, 0x1_401F_EC90, 0x1_420C_D2B0];
        let p = page(entries);
        for (i, head) in HEADS.iter().enumerate() {
            assert!(head.len() >= 5 && head.len() + 14 <= SLOT);
            let s = &p[i * SLOT..(i + 1) * SLOT];
            assert_eq!(&s[..head.len()], *head);
            let jmp = &s[head.len()..];
            assert_eq!(jmp[..6], [0xFF, 0x25, 0, 0, 0, 0]);
            assert_eq!(u64::from_le_bytes(jmp[6..14].try_into().unwrap()) as usize, entries[i] + head.len());
        }
    }

    /// Runs the copies for real, on stand-ins with the stock heads: the head's work and the rest's both happen.
    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    #[test]
    fn a_copied_head_runs_and_returns() {
        extern "C" {
            fn mmap(a: usize, n: usize, p: i32, f: i32, fd: i32, o: i64) -> *mut u8;
        }
        // SAFETY: an anonymous page of our own, written before it is called.
        unsafe {
            let m = mmap(0, 8192, 7, 0x22, -1, 0);
            assert!(m as isize > 0);
            let entries: [usize; 4] = core::array::from_fn(|i| m as usize + 64 * i);
            // The rest of each stand-in: undo the head's pushes, return 40 + its number.
            let rest: [&[u8]; 4] = [
                &[0x83, 0xC0, 39, 0xC3],
                &[0x48, 0x83, 0xC4, 0x28, 0x5F, 0x5E, 0xB8, 41, 0, 0, 0, 0xC3],
                &[0x48, 0x83, 0xC4, 0x60, 0x5E, 0xB8, 42, 0, 0, 0, 0xC3],
                &[0x48, 0x83, 0xC4, 0x60, 0x5E, 0xB8, 43, 0, 0, 0, 0xC3],
            ];
            for i in 0..4 {
                // The entry itself is a jump elsewhere by then: a trap here.
                core::ptr::write_bytes(entries[i] as *mut u8, 0xCC, HEADS[i].len());
                core::ptr::copy_nonoverlapping(rest[i].as_ptr(), (entries[i] + HEADS[i].len()) as *mut u8, rest[i].len());
            }
            let p = page(entries);
            let at = m.add(4096);
            core::ptr::copy_nonoverlapping(p.as_ptr(), at, p.len());
            for i in 0..4 {
                let f: extern "C" fn() -> i32 = core::mem::transmute(at.add(i * SLOT));
                assert_eq!(f(), 40 + i as i32);
            }
        }
    }
}
