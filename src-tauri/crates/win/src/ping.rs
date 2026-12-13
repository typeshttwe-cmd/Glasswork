//! Round-trip time to a host with ICMP echo (the same as `ping`). Used by
//! the network latency widget, only while that widget is on screen.

use std::net::{IpAddr, ToSocketAddrs};
use windows::Win32::NetworkManagement::IpHelper::{
    IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho, ICMP_ECHO_REPLY,
};

/// Resolves `host` (name or IPv4 address) to an IPv4 address.
pub fn resolve(host: &str) -> Option<std::net::Ipv4Addr> {
    let host = host.trim();
    if let Ok(IpAddr::V4(ip)) = host.parse::<IpAddr>() {
        return Some(ip);
    }
    (host, 0)
        .to_socket_addrs()
        .ok()?
        .find_map(|a| match a.ip() {
            IpAddr::V4(ip) => Some(ip),
            _ => None,
        })
}

/// Milliseconds for one echo, or None on timeout or error.
pub fn ping(ip: std::net::Ipv4Addr, timeout_ms: u32) -> Option<u32> {
    unsafe {
        let h = IcmpCreateFile().ok()?;
        let data = *b"glasswork-ping--";
        let mut reply = vec![0u8; std::mem::size_of::<ICMP_ECHO_REPLY>() + data.len() + 64];
        let n = IcmpSendEcho(
            h,
            u32::from_ne_bytes(ip.octets()),
            data.as_ptr() as *const _,
            data.len() as u16,
            None,
            reply.as_mut_ptr() as *mut _,
            reply.len() as u32,
            timeout_ms,
        );
        let _ = IcmpCloseHandle(h);
        if n == 0 {
            return None;
        }
        let r = &*(reply.as_ptr() as *const ICMP_ECHO_REPLY);
        (r.Status == 0).then_some(r.RoundTripTime)
    }
}
