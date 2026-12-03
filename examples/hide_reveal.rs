//! Hide a file in a picture and get it back.
//!
//!     cargo run --release --example hide_reveal -- cover.png secret.txt hidden.png

use std::path::Path;

use stegosaur::{container, Config, ImageCarrier};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [cover, secret, out] = args.as_slice() else {
        return Err("usage: hide_reveal <cover.png> <secret file> <output.png>".into());
    };
    let passphrase = b"change this passphrase";
    let config = Config::default();

    let mut picture = ImageCarrier::load(Path::new(cover))?;
    let data = std::fs::read(secret)?;
    container::embed_single(&mut picture, passphrase, &data, &config)?;
    picture.save(Path::new(out))?;

    let reopened = ImageCarrier::load(Path::new(out))?;
    assert_eq!(container::extract_single(&reopened, passphrase, &config)?, data);
    println!("{} bytes hidden in {out} and read back", data.len());
    Ok(())
}
