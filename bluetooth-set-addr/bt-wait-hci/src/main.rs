use libc;
use std::fs::File;
use std::io;
use std::io::{Read, Write};
use std::os::fd::{FromRawFd, OwnedFd};

const AF_BLUETOOTH: i32 = 31;
const SOCK_RAW: i32 = 3;
const BTPROTO_HCI: i32 = 1;
const HCI_DEV_NONE: u16 = 0xffff;
const HCI_CHANNEL_CONTROL: u16 = 3;
const MGMT_INDEX_NONE: u16 = 0xffff;
const MGMT_EV_CMD_COMPLETE: u16 = 0x0001;
const MGMT_EV_CMD_STATUS: u16 = 0x0002;
const MGMT_OP_READ_INDEX_LIST: u16 = 0x0003;
const MGMT_EV_INDEX_ADDED: u16 = 0x0004;

#[repr(C)]
struct SockAddrHci {
    family: libc::sa_family_t,
    dev: u16,
    channel: u16,
}
struct Reply {
    status: u8,
    data: Vec<u8>,
}

fn open_mgmt_sock() -> io::Result<File> {
    unsafe {
        let fd = libc::socket(AF_BLUETOOTH, SOCK_RAW, BTPROTO_HCI);
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        let owned = OwnedFd::from_raw_fd(fd);
        let addr = SockAddrHci {
            family: libc::AF_BLUETOOTH as _,
            dev: HCI_DEV_NONE,
            channel: HCI_CHANNEL_CONTROL,
        };
        if libc::bind(
            fd,
            &addr as *const SockAddrHci as *const libc::sockaddr,
            size_of::<SockAddrHci>() as libc::socklen_t,
        ) < 0
        {
            return Err(io::Error::last_os_error());
        };
        Ok(File::from(owned))
    }
}

fn header(code: u16, index: u16, len: u16) -> [u8; 6] {
    let mut h = [0; 6];
    h[0..2].copy_from_slice(&code.to_le_bytes());
    h[2..4].copy_from_slice(&index.to_le_bytes());
    h[4..6].copy_from_slice(&len.to_le_bytes());
    h
}
pub fn read(sock: &mut File) -> io::Result<(u16, u16, Vec<u8>)> {
    let mut buf = [0u8; 1024];
    let n = sock.read(&mut buf)?;
    if n < 6 {
        return Err(io::Error::last_os_error());
    }
    let code = u16::from_le_bytes([buf[0], buf[1]]);
    let index = u16::from_le_bytes([buf[2], buf[3]]);
    let len = u16::from_le_bytes([buf[4], buf[5]]) as usize;
    let params = buf
        .get(6..6 + len)
        .ok_or_else(|| io::Error::last_os_error())?;
    Ok((code, index, params.to_vec()))
}
fn send(
    sock: &mut File,
    opcode: u16,
    index: u16,
    params: &[u8],
    mut on_event: impl FnMut(u16, u16, &[u8]),
) -> io::Result<Reply> {
    let mut pkt = header(opcode, index, params.len() as u16).to_vec();
    pkt.extend_from_slice(params);
    sock.write_all(&pkt)?;
    loop {
        let (code, ev_idx, p) = read(sock)?;
        if (code == MGMT_EV_CMD_COMPLETE || code == MGMT_EV_CMD_STATUS)
            && ev_idx == index
            && p.len() >= 3
            && u16::from_le_bytes([p[0], p[1]]) == opcode
        {
            return Ok(Reply {
                status: p[2],
                data: p[3..].to_vec(),
            });
        }
        on_event(code, ev_idx, &p);
    }
}

fn main() -> io::Result<()> {
    let idx = match std::env::args().nth(1){
        None => {0u16}
        Some(s) => s.parse::<u16>().expect("index must be a number"),
    };
    let mut sock = open_mgmt_sock()?;
    let mut added = false;
    let r = send(
        &mut sock,
        MGMT_OP_READ_INDEX_LIST,
        MGMT_INDEX_NONE,
        &[],
        |code, i, _| {
            if code == MGMT_EV_INDEX_ADDED && i == idx {
                added = true;
            }
        },
    )?;
    if r.status !=0 {
        return Err(io::Error::other(format!("read index list failed: 0x{:02x}", r.status)));
    }
    let count = u16::from_le_bytes([r.data[0], r.data[1]]) as usize;
    let listed =
        (0..count).any(|i| u16::from_le_bytes([r.data[2 + 2 * i], r.data[3 + 2 * i]]) == 0);
    if !(listed || added) {
        loop {
            let (code, i, _) = read(&mut sock)?;
            if code == MGMT_EV_INDEX_ADDED && i == idx {
                break;
            }
        }
    }
    Ok(())
}
