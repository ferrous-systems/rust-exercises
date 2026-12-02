#![deny(unused_must_use)]
#![no_main]
#![no_std]

use cortex_m_rt::entry;
use dk::radio::{Channel, Error, Packet};
// this imports `src/lib.rs`to retrieve our global logger + panicking-behavior
use radio_app as _;

const TEN_MS: u32 = 10_000;

#[entry]
fn main() -> ! {
    // initializes the peripherals
    let board = dk::init().unwrap();
    let mut radio = board.radio;
    let mut timer = board.timer;

    // NOTE if you ran `change-channel` then you may need to update the channel here
    radio.set_channel(Channel::_20); // <- must match the Dongle's listening channel

    // A reusable Packet struct that will hold requests and responses
    let mut packet = Packet::new();

    let msg = b"olleh";
    packet.copy_from_slice(msg);

    defmt::println!("sending: {:a}", packet.data());
    radio.send(&mut packet);

    // TODO try uncommenting this line
    // timer.wait(core::time::Duration::from_micros(1000));

    let res = radio.recv_timeout(&mut packet, &mut timer, TEN_MS);

    match res {
        // Note :X means print as uppercase hexadecimal
        Ok(crc) => defmt::println!("received: {:a} (CRC = {:X})", packet.data(), crc),
        Err(Error::Crc(crc)) => defmt::error!("invalid CRC: {:X}", crc),
        Err(Error::Timeout) => defmt::error!("no response within {} ms", TEN_MS / 1_000),
    }

    dk::exit()
}
