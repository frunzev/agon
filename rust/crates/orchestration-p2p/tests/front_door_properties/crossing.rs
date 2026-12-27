use std::io;
use std::net::SocketAddr;

use tokio::net::UdpSocket;

const LONGEST_DATAGRAM: usize = 2048;

pub enum Datagram {
    Outward(Vec<u8>),
    Homeward(Vec<u8>),
}

pub struct Crossing {
    entrance: UdpSocket,
    pub exit: UdpSocket,
    caller: Option<SocketAddr>,
}

impl Crossing {
    pub async fn open(home: SocketAddr) -> io::Result<Self> {
        Ok(Self {
            entrance: UdpSocket::bind((home.ip(), 0)).await?,
            exit: connect_to(home).await?,
            caller: None,
        })
    }

    pub fn entrance_place(&self) -> io::Result<SocketAddr> {
        self.entrance.local_addr()
    }

    pub async fn next_datagram(&mut self) -> io::Result<Datagram> {
        let mut outward = [0; LONGEST_DATAGRAM];
        let mut homeward = [0; LONGEST_DATAGRAM];
        tokio::select! {
            arrival = self.entrance.recv_from(&mut outward) => {
                let (length, caller) = arrival?;
                self.caller = Some(caller);
                Ok(Datagram::Outward(outward[..length].to_vec()))
            }
            arrival = self.exit.recv(&mut homeward) => {
                Ok(Datagram::Homeward(homeward[..arrival?].to_vec()))
            }
        }
    }

    pub async fn carry(&self, datagram: &Datagram) -> io::Result<()> {
        match datagram {
            Datagram::Outward(words) => {
                self.exit.send(words).await?;
            }
            Datagram::Homeward(words) => {
                if let Some(caller) = self.caller {
                    self.entrance.send_to(words, caller).await?;
                }
            }
        }
        Ok(())
    }
}

pub async fn connect_to(home: SocketAddr) -> io::Result<UdpSocket> {
    let exit = UdpSocket::bind((home.ip(), 0)).await?;
    exit.connect(home).await?;
    Ok(exit)
}
