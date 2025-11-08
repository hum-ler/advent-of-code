use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{
        collections::VecDeque,
        sync::mpsc::{self, Receiver, Sender, TryRecvError},
        thread::{self, JoinHandle},
        time::Duration,
    };

    use anyhow::{Context, Result, bail};

    use aoc_2019_intcode::Intcode;

    pub(super) fn part_1(input: &str) -> Result<isize> {
        let (network_sink, network_stream) = mpsc::channel::<Packet>();

        let (nics, nic_sinks) = (0..50)
            .map(|address| {
                let (nic_sink, nic_stream) = mpsc::channel::<Packet>();

                let nic = Nic::new(address, input, network_sink.clone(), nic_stream)?;

                Ok((nic, nic_sink))
            })
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .unzip::<_, _, Vec<_>, Vec<_>>();

        nics.iter().try_for_each(Nic::start)?;

        let mut packets: VecDeque<Packet> = VecDeque::new();
        let y = 'outer: loop {
            // Track the addresses without packets.
            let mut to_poke = [true; 50];

            // Send packets.
            while let Some(packet) = packets.pop_front() {
                if packet.address == 255 {
                    break 'outer packet.y;
                }

                if (0..50).contains(&packet.address) {
                    to_poke[packet.address as usize] = false;
                } else {
                    bail!("Invalid address: {}", packet.address);
                }

                nic_sinks[packet.address as usize].send(packet)?;
            }

            // Poke the rest that did not receive a packet.
            nics.iter()
                .zip(to_poke)
                .filter(|(_, poke)| *poke)
                .try_for_each(|(nic, _)| nic.poke())?;

            // Reduce (not eliminate!) the chance of race conditions.
            thread::sleep(Duration::from_millis(10));

            // Gather packets for the next round.
            loop {
                match network_stream.try_recv() {
                    Ok(packet) => {
                        packets.push_back(packet);
                        continue;
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => bail!("Unexpected disconnection"),
                }
            }
        };

        drop(nic_sinks);
        drop(nics);

        Ok(y)
    }

    pub(super) fn part_2(input: &str) -> Result<isize> {
        let (network_sink, network_stream) = mpsc::channel::<Packet>();

        let (nics, nic_sinks) = (0..50)
            .map(|address| {
                let (nic_sink, nic_stream) = mpsc::channel::<Packet>();

                let nic = Nic::new(address, input, network_sink.clone(), nic_stream)?;

                Ok((nic, nic_sink))
            })
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .unzip::<_, _, Vec<_>, Vec<_>>();

        nics.iter().try_for_each(Nic::start)?;

        let mut prev_nat_y: Option<isize> = None;
        let mut next_nat_packet: Option<Packet> = None;
        let mut network_is_idle = false;
        let mut packets: VecDeque<Packet> = VecDeque::new();
        loop {
            // Track the addresses without packets.
            let mut to_poke = [true; 50];

            // Send the idle packet if network is idle.
            if network_is_idle && let Some(mut nat_packet) = next_nat_packet {
                if prev_nat_y == Some(nat_packet.y) {
                    break;
                }

                nat_packet.address = 0;

                prev_nat_y = Some(nat_packet.y);
                to_poke[0] = false;
                network_is_idle = false;

                nic_sinks[0].send(nat_packet)?;
            }

            // Send packets.
            while let Some(packet) = packets.pop_front() {
                if packet.address == 255 {
                    next_nat_packet = Some(packet);

                    continue;
                }

                if (0..50).contains(&packet.address) {
                    to_poke[packet.address as usize] = false;
                } else {
                    bail!("Invalid address: {}", packet.address);
                }

                nic_sinks[packet.address as usize].send(packet)?;
            }

            // Poke the rest that did not receive a packet.
            nics.iter()
                .zip(to_poke)
                .filter(|(_, poke)| *poke)
                .try_for_each(|(nic, _)| nic.poke())?;

            // Reduce (not eliminate!) the chance of race conditions.
            thread::sleep(Duration::from_millis(10));

            // Gather packets for the next round.
            loop {
                match network_stream.try_recv() {
                    Ok(packet) => {
                        packets.push_back(packet);
                        continue;
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => bail!("Unexpected disconnection"),
                }
            }

            // Check whether network is idle.
            if packets.is_empty() {
                network_is_idle = true;
            }
        }

        drop(nic_sinks);
        drop(nics);

        prev_nat_y.context("Cannot determine y sent twice in row")
    }

    #[derive(Clone, Copy, PartialEq)]
    struct Packet {
        address: isize,
        x: isize,
        y: isize,
    }

    struct Nic {
        address: isize,
        intcode_input: Option<Sender<isize>>,
        intcode_join_handle: Option<JoinHandle<Result<()>>>,
        rx_packet_join_handle: Option<JoinHandle<Result<()>>>,
        rx_value_join_handle: Option<JoinHandle<Result<()>>>,
    }

    impl Drop for Nic {
        fn drop(&mut self) {
            drop(self.intcode_input.take());

            if let Some(join_handle) = self.intcode_join_handle.take() {
                let _ = join_handle.join();
            }
            if let Some(join_handle) = self.rx_packet_join_handle.take() {
                let _ = join_handle.join();
            }
            if let Some(join_handle) = self.rx_value_join_handle.take() {
                let _ = join_handle.join();
            }
        }
    }

    impl Nic {
        fn new(
            address: isize,
            program: &str,
            network_input: Sender<Packet>,
            network_output: Receiver<Packet>,
        ) -> Result<Self> {
            let (mut intcode, intcode_input, intcode_output) = Intcode::new(program)?;

            let intcode_join_handle = thread::spawn(move || intcode.run());

            let input = intcode_input.clone();
            let rx_packet_join_handle =
                thread::spawn(move || Self::rx_packet(address, network_output, input));

            let rx_value_join_handle =
                thread::spawn(move || Self::rx_intcode_value(intcode_output, network_input));

            Ok(Self {
                address,
                intcode_input: Some(intcode_input),
                intcode_join_handle: Some(intcode_join_handle),
                rx_packet_join_handle: Some(rx_packet_join_handle),
                rx_value_join_handle: Some(rx_value_join_handle),
            })
        }

        /// Handles receiving of values from intcode.
        fn rx_intcode_value(
            intcode_output: Receiver<isize>,
            network_input: Sender<Packet>,
        ) -> Result<()> {
            while let Ok(address) = intcode_output.recv() {
                let x = intcode_output.recv()?;
                let y = intcode_output.recv()?;

                network_input.send(Packet { address, x, y })?;
            }

            Ok(())
        }

        /// Handles receiving of packets from network.
        fn rx_packet(
            address: isize,
            network_output: Receiver<Packet>,
            intcode_input: Sender<isize>,
        ) -> Result<()> {
            while let Ok(packet) = network_output.recv() {
                if packet.address != address {
                    bail!(
                        "Incorrect recipent (intended: {}, actual: {})",
                        packet.address,
                        address
                    );
                }

                intcode_input.send(packet.x)?;
                intcode_input.send(packet.y)?;
            }

            Ok(())
        }

        fn start(&self) -> Result<()> {
            let Some(intcode_input) = &self.intcode_input else {
                bail!("Cannot retrieve intcode input");
            };

            Ok(intcode_input.send(self.address)?)
        }

        fn poke(&self) -> Result<()> {
            let Some(intcode_input) = &self.intcode_input else {
                bail!("Cannot retrieve intcode input");
            };

            Ok(intcode_input.send(-1)?)
        }
    }
}
