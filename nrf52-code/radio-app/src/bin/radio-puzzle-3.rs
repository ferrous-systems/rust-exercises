#![deny(unused_must_use)]
#![no_main]
#![no_std]

use cortex_m_rt::entry;
use dk::radio::{Channel, Packet};
use heapless::LinearMap;
// this imports `src/lib.rs`to retrieve our global logger + panicking-behavior
use radio_app as _;

const TEN_MS: u32 = 10_000;

#[entry]
fn main() -> ! {
    let board = dk::init().unwrap();
    let mut radio = board.radio;
    let mut timer = board.timer;

    // dongle-fw uses channel 20 by default
    // NOTE if you ran `change-channel` then you may need to update the channel here
    radio.set_channel(Channel::_20); // <- must match the Dongle's listening channel

    // capacity (128) should be large enough for the ASCII range
    let dict = LinearMap::<u8, u8, 128>::new();

    // A reusable Packet struct that will hold requests and responses
    let mut packet = Packet::new();

    // TODO do the whole printable ASCII range from ' ' (0x20) to '~' (0x7E)
    let start_byte = b'A';
    let end_byte = b'B';
    for input in start_byte..=end_byte {
        let Ok(data) = dk::send_recv(&mut packet, &[input], &mut radio, &mut timer, TEN_MS) else {
            defmt::error!("no response or response packet was corrupted");
            dk::exit()
        };

        // response should be one byte large
        if data.len() != 1 {
            defmt::error!("response packet was not a single byte");
            dk::exit()
        }

        let _output = data[0];
        // TODO insert the key-value pair
        // dict.insert(/* ? */, /* ? */).expect("dictionary full");
    }

    defmt::println!("{}", defmt::Debug2Format(&dict));
    //                    ^^^^^^^^^^^^^^^^^^^ this adapter is currently needed to log `heapless`
    //                                        data structures (like `LinearMap` here) with `defmt`

    dk::exit()
}
