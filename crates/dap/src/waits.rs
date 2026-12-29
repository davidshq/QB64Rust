//! The BASIC line of a program paused while it waits, in `_LIMIT`, `_DELAY`, `SLEEP` or `INPUT`, on Windows. `lldb`
//! debugs through `lldb-server` there ([`crate::LLDB_ENV`]) and then knows none of Windows' DLLs, so it finds no way
//! from the wait back to the program. `lldb-server` does know them: at a pause with no BASIC frame, `lldb` is given
//! the DLLs a wait goes through.

use crate::proxy::Proxy;
use crate::stack;
use serde_json::json;
use std::io::Read;

/// The DLLs a wait goes through. No others are given: with all 52 of a program with a window, the graphics driver's
/// among them, reading the stacks took 20 s and more (measured, 2026-12-28).
const DLLS: [&str; 6] = [
    "ntdll.dll",
    "kernel32.dll",
    "kernelbase.dll",
    "ucrtbase.dll",
    "user32.dll",
    "win32u.dll",
];

/// The start of a DLL's file that is read for [`preferred_base`].
const HEADERS: u64 = 4096;

/// Gives `lldb` the DLLs of a wait when the program's thread, paused, shows no BASIC frame. `lldb` keeps them, so this
/// is done once a session. What fails here leaves the stack as it was: the pause is reported all the same.
pub fn find_line(p: &mut Proxy) -> Result<(), String> {
    let Some(s) = p.state.session.as_ref().filter(|s| !s.dlls_given) else {
        return Ok(());
    };
    let Some(thread) = s.program_thread else {
        return Ok(());
    };
    let (frames, _) = stack::backend_frames(p, &json!(thread))?;
    let Some(s) = p.state.session.as_mut() else {
        return Ok(());
    };
    if frames.iter().any(|f| s.basic_frame(f).is_some()) {
        return Ok(());
    }
    s.dlls_given = true;
    let list = lldb(p, "process plugin packet send qXfer:libraries:read::0,1ffff")?;
    for (path, at) in loaded(&list) {
        let Some(slide) = base_of(&path).and_then(|base| at.checked_sub(base)) else {
            continue;
        };
        // In quotes `lldb` reads a backslash as an escape.
        let path = path.replace('\\', "/");
        lldb(p, &format!("target modules add \"{path}\""))?;
        lldb(p, &format!("target modules load --file \"{path}\" --slide {slide}"))?;
    }
    Ok(())
}

/// Steps out of frame number `frame`, the last before the BASIC line, and of all it called, in one step of `lldb`'s.
/// A `stepOut` for each frame stops in Windows' `Sleep` on the way, which libqb's other threads run too: `lldb` lets
/// them past its breakpoint there, and probably the program's thread with them at times, so that the step never ended
/// (once in 1,400 steps, measured 2026-12-28).
pub fn leave(p: &mut Proxy, thread: i64, frame: usize) -> Result<(), String> {
    // The thread first: at a pause `lldb` has the one selected that Windows made for it.
    for command in [
        format!("thread select -t {thread}"),
        format!("frame select {frame}"),
        "thread step-out".to_string(),
    ] {
        match lldb(p, &command) {
            Ok(said) if !said.contains("error:") => {}
            _ => return p.send("stepOut", json!({"threadId": thread})),
        }
    }
    Ok(())
}

/// What `lldb` says to one of its own commands. It runs in the frame `lldb` has selected, the top one at a stop: a
/// `frameId` in the request changes nothing (measured with a recursive SUB, 2026-12-28).
pub(crate) fn lldb(p: &mut Proxy, command: &str) -> Result<String, String> {
    let body = p.call(
        "evaluate",
        json!({"expression": format!("`{command}"), "context": "repl"}),
    )?;
    Ok(body["result"].as_str().unwrap_or("").to_string())
}

/// The path and the address of each of [`DLLS`] in the list of `lldb-server`:
/// `<library name="<System32>\ntdll.dll"><section address="0x7ffa52530000"/></library>`.
fn loaded(list: &str) -> Vec<(String, u64)> {
    list.split("<library name=\"")
        .skip(1)
        .filter_map(|entry| {
            let (path, rest) = entry.split_once('"')?;
            let name = path.rsplit('\\').next()?;
            if !DLLS.iter().any(|dll| dll.eq_ignore_ascii_case(name)) {
                return None;
            }
            let (_, rest) = rest.split_once("address=\"0x")?;
            let (address, _) = rest.split_once('"')?;
            Some((path.to_string(), u64::from_str_radix(address, 16).ok()?))
        })
        .collect()
}

/// [`preferred_base`] of the file at `path`.
fn base_of(path: &str) -> Option<u64> {
    let mut headers = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(HEADERS)
        .read_to_end(&mut headers)
        .ok()?;
    preferred_base(&headers)
}

/// The address a 64-bit DLL asks for in its headers (`ImageBase`), from which `lldb` counts where its parts are.
fn preferred_base(file: &[u8]) -> Option<u64> {
    let bytes = |at: usize, n: usize| file.get(at..at.checked_add(n)?);
    let pe = usize::try_from(u32::from_le_bytes(bytes(0x3c, 4)?.try_into().ok()?)).ok()?;
    let optional = pe.checked_add(24)?;
    if bytes(pe, 4)? != b"PE\0\0" || bytes(optional, 2)? != [0x0b, 0x02] {
        return None;
    }
    let base = bytes(optional.checked_add(24)?, 8)?;
    Some(u64::from_le_bytes(base.try_into().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_dlls_of_a_wait_are_taken_from_the_list() {
        let list = "  packet: qXfer:libraries:read::0,1ffff\nresponse: l<library-list>\
            <library name=\"<games>\\a.exe\"><section address=\"0x7ff747180000\"/></library>\
            <library name=\"<System32>\\gdi32.dll\"><section address=\"0x7ffa52260000\"/></library>\
            <library name=\"<System32>\\KernelBase.dll\"><section address=\"0x7ffa4f770000\"/></library>\
            <library name=\"<System32>\\ntdll.dll\"><section address=\"0x7ffa52530000\"/></library>\
            </library-list>";
        assert_eq!(
            loaded(list),
            [
                ("<System32>\\KernelBase.dll".to_string(), 0x7ffa_4f77_0000),
                ("<System32>\\ntdll.dll".to_string(), 0x7ffa_5253_0000),
            ]
        );
        assert!(loaded("error: UNIMPLEMENTED").is_empty());
    }

    #[test]
    fn the_base_is_read_from_a_64_bit_header_only() {
        let mut file = vec![0; 0x200];
        file[0x3c] = 0x80;
        file[0x80..0x84].copy_from_slice(b"PE\0\0");
        file[0x98..0x9a].copy_from_slice(&[0x0b, 0x02]);
        file[0xb0..0xb8].copy_from_slice(&0x1_8000_0000_u64.to_le_bytes());
        assert_eq!(preferred_base(&file), Some(0x1_8000_0000));
        file[0x98] = 0x0c;
        assert_eq!(preferred_base(&file), None);
        assert_eq!(preferred_base(&file[..0x40]), None);
        assert_eq!(preferred_base(b""), None);
    }
}
