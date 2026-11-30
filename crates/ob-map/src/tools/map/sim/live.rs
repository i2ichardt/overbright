//! Live telemetry: a run's channels as one JSON line per tick over UDP, to this machine only
//! (docs/modding/asset-format/runs.md, "Live telemetry"). The line carries the player's car as the run file
//! writes it (positions to 1 cm, times to 1 ms, the pedals to 1/1000), so an outside tool and the run file
//! agree tick for tick. Sending reads the run and changes nothing in it.

use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};

use super::format::{CarSample, Drive, StateHash};

/// What `--telemetry` takes when it names only a port.
pub const LOOPBACK: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

/// Where `--telemetry <port>` or `--telemetry <address>:<port>` sends to: only this machine's own addresses
/// (127.0.0.0/8, `::1`, `localhost`) are taken; anything else is refused, so a run never sends off the machine.
pub fn parse_target(s: &str) -> Result<SocketAddr, String> {
    if let Ok(port) = s.parse::<u16>() {
        return if port == 0 {
            Err("--telemetry: port 0 is not a port".into())
        } else {
            Ok(SocketAddr::new(LOOPBACK, port))
        };
    }
    let bad = || format!("--telemetry: `{s}` is not a port or a local address and port (127.0.0.1:9000)");
    let (host, port) = s.rsplit_once(':').ok_or_else(bad)?;
    let port: u16 = port.parse().ok().filter(|p| *p != 0).ok_or_else(bad)?;
    let host = host.trim_start_matches('[').trim_end_matches(']');
    let ip: IpAddr = if host.eq_ignore_ascii_case("localhost") { LOOPBACK } else { host.parse().map_err(|_| bad())? };
    if !ip.is_loopback() {
        return Err(format!("--telemetry: {ip} is not a local address; telemetry stays on this machine (127.0.0.1)"));
    }
    Ok(SocketAddr::new(ip, port))
}

/// The line of one tick: the player's car and the state hash after the tick (as `H` writes it). A car without
/// the drive channels has `null` for the gear, rpm and pedals.
pub fn line(tick: u64, time: f32, car: &CarSample, hash: StateHash) -> String {
    let p = car.position;
    let mut o = format!(
        "{{\"tick\":{tick},\"time\":{time:.3},\"car\":{},\"x\":{:.2},\"y\":{:.2},\"z\":{:.2},\"speed\":{:.2},\"lap\":{},\"checkpoint\":{},\"place\":{}",
        car.id, p.x, p.y, p.z, car.speed, car.lap, car.checkpoint, car.place
    );
    match &car.drive {
        Some(Drive { gear, rpm, throttle, brake, handbrake, steer, nitrous }) => o.push_str(&format!(
            ",\"gear\":{gear},\"rpm\":{rpm:.0},\"throttle\":{throttle:.3},\"brake\":{brake:.3},\"handbrake\":{handbrake:.3},\"steer\":{steer:.3},\"nitrous\":{}",
            u8::from(*nitrous)
        )),
        None => o.push_str(",\"gear\":null,\"rpm\":null,\"throttle\":null,\"brake\":null,\"handbrake\":null,\"steer\":null,\"nitrous\":null"),
    }
    o.push_str(&format!(",\"hash\":\"{:016x}\"}}", hash.0));
    o
}

/// A UDP socket to a local port. A send that fails (nobody listening, a full buffer) is dropped: telemetry never
/// waits and never stops the run.
pub struct Sender {
    sock: UdpSocket,
    to: SocketAddr,
    /// Lines handed to the socket.
    pub sent: u64,
}

impl Sender {
    /// A sender to `to`, which must be a local address.
    pub fn new(to: SocketAddr) -> Result<Sender, String> {
        if !to.ip().is_loopback() {
            return Err(format!("telemetry: {} is not a local address", to.ip()));
        }
        let bind = SocketAddr::new(if to.is_ipv4() { LOOPBACK } else { IpAddr::V6(std::net::Ipv6Addr::LOCALHOST) }, 0);
        let sock = UdpSocket::bind(bind).map_err(|e| format!("telemetry: {e}"))?;
        sock.set_nonblocking(true).map_err(|e| format!("telemetry: {e}"))?;
        Ok(Sender { sock, to, sent: 0 })
    }

    /// Where it sends to.
    pub fn target(&self) -> SocketAddr {
        self.to
    }

    /// Send one line (a `\n` is added).
    pub fn send(&mut self, line: &str) {
        let mut b = line.as_bytes().to_vec();
        b.push(b'\n');
        if self.sock.send_to(&b, self.to).is_ok() {
            self.sent += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::map::sim::format::CarKind;
    use glam::{Quat, Vec3};

    fn car(drive: bool) -> CarSample {
        CarSample {
            id: 0,
            kind: CarKind::Player,
            position: Vec3::new(1.234, -5.678, 0.5),
            rotation: Quat::IDENTITY,
            speed: 12.345,
            lap: 0,
            checkpoint: 1,
            place: 2,
            wheels: None,
            drive: drive.then_some(Drive {
                gear: 3,
                rpm: 4521.4,
                throttle: 0.5,
                brake: 0.0,
                handbrake: 0.0,
                steer: -0.25,
                nitrous: true,
            }),
        }
    }

    #[test]
    fn only_local_addresses_are_taken() {
        assert_eq!(parse_target("9000"), Ok("127.0.0.1:9000".parse().unwrap()));
        assert_eq!(parse_target("127.0.0.1:9000"), Ok("127.0.0.1:9000".parse().unwrap()));
        assert_eq!(parse_target("localhost:7"), Ok("127.0.0.1:7".parse().unwrap()));
        assert_eq!(parse_target("[::1]:9"), Ok("[::1]:9".parse().unwrap()));
        for bad in [
            "0",
            "192.168.1.5:9000",
            "0.0.0.0:9000",
            "8.8.8.8:1",
            "example.com:80",
            "[::]:9",
            "x",
            "70000",
            "127.0.0.1:",
            "10.0.0.1",
        ] {
            assert!(parse_target(bad).is_err(), "{bad}");
        }
        assert!(Sender::new("192.168.1.5:9".parse().unwrap()).is_err());
    }

    #[test]
    fn a_line_is_json_with_the_files_rounding() {
        let v: serde_json::Value = serde_json::from_str(&line(7, 0.1166, &car(true), StateHash(0xabc))).unwrap();
        assert_eq!(
            (v["tick"].as_u64(), v["x"].as_f64(), v["gear"].as_i64(), v["rpm"].as_f64()),
            (Some(7), Some(1.23), Some(3), Some(4521.0))
        );
        assert_eq!(v["nitrous"], 1);
        assert_eq!(v["hash"], "0000000000000abc");
        let v: serde_json::Value = serde_json::from_str(&line(0, 0.0, &car(false), StateHash::default())).unwrap();
        assert!(v["gear"].is_null());
        assert_eq!(v["speed"].as_f64(), Some(12.35));
    }

    #[test]
    fn a_line_reaches_a_local_listener() {
        let rx = UdpSocket::bind("127.0.0.1:0").unwrap();
        rx.set_read_timeout(Some(std::time::Duration::from_secs(2))).unwrap();
        let mut tx = Sender::new(rx.local_addr().unwrap()).unwrap();
        tx.send(&line(1, 0.0, &car(true), StateHash::default()));
        let mut buf = [0u8; 1024];
        let n = rx.recv(&mut buf).unwrap();
        let text = std::str::from_utf8(&buf[..n]).unwrap();
        assert!(text.ends_with("}\n") && serde_json::from_str::<serde_json::Value>(text.trim()).is_ok());
    }
}
