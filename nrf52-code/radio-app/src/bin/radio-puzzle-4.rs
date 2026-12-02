#![deny(unused_must_use)]
#![no_main]
#![no_std]

use cortex_m_rt::entry;
use heapless::Vec;
// this imports `src/lib.rs`to retrieve our global logger + panicking-behavior
use radio_app as _;

#[entry]
fn main() -> ! {
    dk::init().unwrap();

    // a buffer with capacity for 2 bytes
    let mut buffer = Vec::<u8, 2>::new();
    //                content type ^^  ^ capacity

    // do some insertions
    buffer.push(b'H').expect("buffer full");
    buffer.push(b'i').expect("buffer full");

    // look into the contents so far
    defmt::println!("{:02x}", &buffer);

    // or more readable
    // NOTE :a format works as long as you only push bytes in the ASCII range (0..=127)
    defmt::println!("{:a}", buffer);

    // heapless::Vec implements FromIterator
    let my_vec: Vec<u8, 10> = b"Hello!".iter().copied().collect();
    defmt::println!("{:a}", &my_vec);

    dk::exit()
}
