#![deny(unused_must_use)]
#![no_main]
#![no_std]

use cortex_m_rt::entry;
use dk::radio::{Channel, Packet};
use heapless::{LinearMap, Vec};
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

    // A reusable Packet struct that will hold requests and responses
    let mut packet = Packet::new();

    /* # Build a dictionary */
    let mut cipher_to_plain: LinearMap<u8, u8, 128> = LinearMap::new();
    let start_byte = b' ';
    let end_byte = b'~';
    let printable_ascii = start_byte..=end_byte;
    for plain in printable_ascii {
        // send the plaintext
        defmt::info!("> Send plain 0x{:02x} ('{}')", plain, plain as char);

        // response should be valid and one byte long
        let cipher = if let Ok(cipher) =
            dk::send_recv(&mut packet, &[plain], &mut radio, &mut timer, TEN_MS)
            && cipher.len() == 1
        {
            cipher[0]
        } else {
            defmt::error!("no response or response packet was corrupted");
            dk::exit()
        };

        // get back the ciphertext, which we use as the key in our map
        defmt::info!("< Rcv cipher 0x{:02x} ('{}')", cipher, cipher as char);
        cipher_to_plain
            .insert(cipher, plain)
            .expect("dictionary full");
    }

    /* # Retrieve the secret string */
    let Ok(secret) = dk::send_recv(&mut packet, &[], &mut radio, &mut timer, TEN_MS) else {
        defmt::error!("no response or response packet was corrupted");
        dk::exit()
    };

    defmt::println!("ciphertext: {:a}", secret);

    /* # Decrypt the string */
    let decrypted: Vec<u8, 128> = secret
        .iter()
        .map(|cipherletter| cipher_to_plain[cipherletter])
        .collect();

    defmt::println!("plaintext: {:a}", decrypted);

    /* # (NEW) Verify decrypted text */
    let Ok(response) = dk::send_recv(&mut packet, &decrypted, &mut radio, &mut timer, TEN_MS)
    else {
        defmt::error!("no response or response packet was corrupted");
        dk::exit()
    };

    defmt::println!("Dongle response: {:a}", response);

    dk::exit()
}
