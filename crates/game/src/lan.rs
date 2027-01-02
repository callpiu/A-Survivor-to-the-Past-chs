//! One short-lived room, owned by the host's Link. Only the selected LAN or virtual adapter listens.
//! LAN frames are newline-delimited JSON. A versioned greeting precedes any game messages.
//! No profile keys, HTTP requests or external discovery services are involved.
use super::{Event, Link, Msg, Server, MAX};
use std::{
    io::{self, ErrorKind, Read, Write},
    net::{IpAddr, Ipv4Addr, SocketAddrV4, TcpListener, TcpStream},
    sync::mpsc::{self, Receiver, Sender, TryRecvError},
    thread,
    time::{Duration, Instant},
};
const LIMIT: usize = 16384;
const TIMEOUT: Duration = Duration::from_secs(6);

const PORT: u16 = 27861;

fn radmin(ip: Ipv4Addr) -> bool {
    ip.octets()[0] == 26
}

fn local(ip: Ipv4Addr) -> bool {
    ip.is_private() || ip.is_link_local() || ip.is_loopback() || radmin(ip)
}

// 26/8 is not RFC1918 space. Require a virtual LAN route, never send the
// game greeting over an unrelated default route when the adapter is down.
fn virtual_route(dest: SocketAddrV4) -> io::Result<()> {
    if radmin(*dest.ip()) {
        let probe = std::net::UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
        probe.connect(dest)?;
        if !matches!(probe.local_addr()?.ip(), IpAddr::V4(src) if radmin(src)) {
            return Err(ErrorKind::NetworkUnreachable.into());
        }
    }
    Ok(())
}

pub fn interfaces() -> Vec<String> {
    let mut ips = Vec::new();
    for i in if_addrs::get_if_addrs().unwrap_or_default() {
        if i.oper_status == if_addrs::IfOperStatus::Down {
            continue;
        }
        if let IpAddr::V4(ip) = i.ip() {
            if local(ip) && !ip.is_loopback() {
                let name = i.name.to_ascii_lowercase();
                let virtual_net = [
                    "vpn",
                    "tun",
                    "vmnet",
                    "virtual",
                    "vethernet",
                    "docker",
                    "tailscale",
                ]
                .iter()
                .any(|p| name.contains(p));
                ips.push((
                    virtual_net,
                    ip.is_link_local(),
                    !name.starts_with("wlan"),
                    ip,
                ));
            }
        }
    }
    ips.sort();
    ips.into_iter()
        .map(|(_, _, _, ip)| ip.to_string())
        .collect()
}

pub fn address(input: &str) -> Option<SocketAddrV4> {
    let addr = match input.trim().split_once(':') {
        Some((host, port)) if port.bytes().all(|c| c.is_ascii_digit()) => {
            SocketAddrV4::new(host.parse().ok()?, port.parse().ok()?)
        }
        Some(_) => return None,
        None => SocketAddrV4::new(input.trim().parse().ok()?, PORT),
    };
    (local(*addr.ip()) && addr.port() != 0).then_some(addr)
}

struct Wire {
    stream: TcpStream,
    input: Vec<u8>,
    output: Vec<u8>,
    born: Instant,
    joined: bool,
    failed: bool,
    window: Instant,
    frames: u32,
}
impl Wire {
    fn new(stream: TcpStream) -> io::Result<Self> {
        stream.set_nonblocking(true)?;
        stream.set_nodelay(true)?;
        Ok(Self {
            stream,
            input: vec![],
            output: vec![],
            born: Instant::now(),
            joined: false,
            failed: false,
            window: Instant::now(),
            frames: 0,
        })
    }
    fn send(&mut self, line: &str) {
        if self.output.len() + line.len() > LIMIT * 8 || line.contains('\n') {
            self.failed = true;
            return;
        }
        self.output.extend_from_slice(line.as_bytes());
        self.output.push(b'\n');
    }
    fn pump(&mut self) -> io::Result<Vec<String>> {
        if self.failed || (!self.joined && self.born.elapsed() > TIMEOUT) {
            return Err(ErrorKind::TimedOut.into());
        }
        if !self.output.is_empty() {
            match self.stream.write(&self.output) {
                Ok(0) => return Err(ErrorKind::WriteZero.into()),
                Ok(n) => {
                    self.output.drain(..n);
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => {}
                Err(e) => return Err(e),
            }
        }
        let mut buf = [0; 8192];
        match self.stream.read(&mut buf) {
            Ok(0) => return Err(ErrorKind::UnexpectedEof.into()),
            Ok(n) => self.input.extend_from_slice(&buf[..n]),
            Err(e) if e.kind() == ErrorKind::WouldBlock => return Ok(vec![]),
            Err(e) => return Err(e),
        }
        let mut lines = Vec::new();
        if self.window.elapsed() >= Duration::from_secs(1) {
            self.window = Instant::now();
            self.frames = 0
        }
        while let Some(end) = self.input.iter().position(|&b| b == b'\n') {
            self.frames += 1;
            if end > LIMIT + 2 || self.frames > 480 {
                return Err(ErrorKind::InvalidData.into());
            }
            let s = std::str::from_utf8(&self.input[..end]).map_err(|_| ErrorKind::InvalidData)?;
            lines.push(s.to_owned());
            self.input.drain(..=end);
        }
        if self.input.len() > LIMIT + 2 {
            return Err(ErrorKind::InvalidData.into());
        }
        Ok(lines)
    }
}

fn notice(s: Server) -> String {
    format!("S {}", serde_json::to_string(&s).unwrap())
}
fn greeting() -> String {
    format!("ASTP-LAN/2 {}", crate::title::VERSION)
}
fn link(
    run: impl FnOnce(Receiver<String>, Sender<Event>) -> io::Result<()> + Send + 'static,
) -> Link {
    let (tx, out) = mpsc::channel();
    let (incoming, rx) = mpsc::channel();
    thread::spawn(move || {
        if let Err(e) = run(out, incoming.clone()) {
            let _ = incoming.send(Event::Closed(e.to_string()));
        }
    });
    Link { tx, rx }
}

pub fn join(addr: SocketAddrV4) -> Link {
    link(move |out, incoming| {
        virtual_route(addr)?;
        let mut peer = Wire::new(TcpStream::connect_timeout(&addr.into(), TIMEOUT)?)?;
        peer.send(&greeting());
        loop {
            loop {
                match out.try_recv() {
                    Ok(s) => peer.send(&s),
                    Err(TryRecvError::Disconnected) => return Ok(()),
                    Err(TryRecvError::Empty) => break,
                }
            }
            for s in peer.pump()? {
                peer.joined = true;
                if incoming.send(Event::Text(s)).is_err() {
                    return Ok(());
                }
            }
            thread::sleep(Duration::from_millis(1));
        }
    })
}

fn broadcast(peers: &mut [Option<Wire>], except: usize, line: &str) {
    for (id, sock) in peers.iter_mut().enumerate() {
        if id != except {
            if let Some(w) = sock.as_mut().filter(|w| w.joined) {
                w.send(line)
            }
        }
    }
}

pub fn host(addr: SocketAddrV4) -> io::Result<Link> {
    if !local(*addr.ip()) {
        return Err(ErrorKind::InvalidInput.into());
    }
    let listener = TcpListener::bind(addr)?;
    listener.set_nonblocking(true)?;
    let room = listener.local_addr()?.to_string();
    Ok(link(move |out, incoming| {
        let mut peers: [Option<Wire>; MAX] = Default::default();
        let mut playing = false;
        let _ = incoming.send(Event::Text(notice(Server::Hello {
            slot: 0,
            room: room.clone(),
            peers: vec![],
        })));
        loop {
            loop {
                match out.try_recv() {
                    Err(TryRecvError::Disconnected) => return Ok(()),
                    Err(TryRecvError::Empty) => break,
                    Ok(s) if s == "ping" => {
                        let _ = incoming.send(Event::Text("pong".into()));
                    }
                    Ok(s) => {
                        match serde_json::from_str::<Msg>(&s) {
                            Ok(Msg::Start(_)) => playing = true,
                            Ok(Msg::Lobby) => playing = false,
                            _ => {}
                        }
                        broadcast(&mut peers, 0, &format!("0 {s}"));
                    }
                }
            }
            if let Ok((socket, remote)) = listener.accept() {
                if let IpAddr::V4(ip) = remote.ip() {
                    if local(ip) && radmin(ip) == radmin(*addr.ip()) {
                        if let Ok(mut w) = Wire::new(socket) {
                            if let Some(id) = (1..MAX).find(|&id| peers[id].is_none() && !playing) {
                                peers[id] = Some(w);
                            } else {
                                let reason = if playing { "started" } else { "full" };
                                w.send(&notice(Server::Error { e: reason.into() }));
                                let _ = w.pump();
                            }
                        }
                    }
                }
            }
            for id in 1..MAX {
                let Some(mut w) = peers[id].take() else {
                    continue;
                };
                let slot = id as u8;
                let Ok(lines) = w.pump() else {
                    if w.joined {
                        let left = notice(Server::Leave { s: slot });
                        broadcast(&mut peers, id, &left);
                        let _ = incoming.send(Event::Text(left));
                    }
                    continue;
                };
                for s in lines {
                    if !w.joined {
                        if s != greeting() || playing {
                            let reason = if playing { "started" } else { "version" };
                            w.send(&notice(Server::Error { e: reason.into() }));
                            let _ = w.pump();
                            w.failed = true;
                            break;
                        }
                        let others = (0..MAX)
                            .filter(|&j| j == 0 || peers[j].as_ref().is_some_and(|p| p.joined))
                            .map(|j| j as u8)
                            .collect();
                        w.send(&notice(Server::Hello {
                            slot,
                            room: room.clone(),
                            peers: others,
                        }));
                        w.joined = true;
                        let joined = notice(Server::Join { s: slot });
                        broadcast(&mut peers, id, &joined);
                        let _ = incoming.send(Event::Text(joined));
                    } else if s == "ping" {
                        w.send("pong")
                    } else {
                        if s.len() > LIMIT
                            || matches!(serde_json::from_str::<Msg>(&s), Err(_) | Ok(Msg::Start(_)))
                        {
                            w.failed = true;
                            break;
                        }
                        let line = format!("{slot} {s}");
                        broadcast(&mut peers, id, &line);
                        let _ = incoming.send(Event::Text(line));
                    }
                }
                peers[id] = Some(w);
            }
            thread::sleep(Duration::from_millis(1));
        }
    }))
}
