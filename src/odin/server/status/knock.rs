//! UDP port knocking, for servers that never answer A2S (#1571).
//!
//! UDP has no handshake, but a datagram sent on a connected socket to a port nobody has
//! bound comes back as ICMP port-unreachable, which the next `recv` reports as
//! `ConnectionRefused`. Silence or a reply means something owns the port. Only loopback
//! is knocked: a remote firewall that drops packets would make every port look open.

use std::io::ErrorKind;
use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};
use std::time::Duration;

const KNOCK_TIMEOUT: Duration = Duration::from_millis(200);

pub fn udp_port_open(port: u16) -> bool {
  let target = SocketAddrV4::new(Ipv4Addr::LOCALHOST, port);
  let Ok(socket) = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)) else {
    return false;
  };
  if socket.connect(target).is_err() || socket.set_read_timeout(Some(KNOCK_TIMEOUT)).is_err() {
    return false;
  }
  if let Err(e) = socket.send(&[0]) {
    return e.kind() != ErrorKind::ConnectionRefused;
  }
  let mut buf = [0u8; 64];
  match socket.recv(&mut buf) {
    Ok(_) => true,
    Err(e) => e.kind() != ErrorKind::ConnectionRefused,
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn a_bound_port_is_open_and_a_released_one_is_closed() {
    let listener = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    assert!(udp_port_open(port));

    drop(listener);
    assert!(!udp_port_open(port));
  }
}
