use std::error::Error;
use std::path::Path;

use foo::{DitherOptions, floyd_steinberg_dither_with_options};

fn main() -> Result<(), Box<dyn Error>> {
    let input_path = Path::new("generic.jpg");
    let output_path = Path::new("generic_dithered.png");

    let image = image::open(input_path)?;
    let options = DitherOptions {
        gamma: 1.8,
        threshold: 0.6,
        diffusion_strength: 0.75,
        shadow_lift: 0.40,
        ..Default::default()
    };
    let dithered = floyd_steinberg_dither_with_options(&image, options);
    dithered.save(output_path)?;

    println!("Dithered image saved to {}", output_path.display());

    Ok(())
}
