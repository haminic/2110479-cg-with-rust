use hsv_to_rgb::hsv_to_rgb;
use image::{ImageBuffer, Rgb};
use num_complex::Complex;
use rayon::prelude::*;
use std::time::Instant;

fn main() {
    let image_width: u32 = 1920;
    let image_height: u32 = 1080;
    let max_iterations: u32 = 1000;

    let mut imgbuf = ImageBuffer::new(image_width, image_height);

    let x_min: f64 = -2.0;
    let x_max: f64 = 1.0;
    let y_min: f64 = -1.0;
    let y_max: f64 = 1.0;

    let start = Instant::now();

    // TODO: Calculate all pixels in parallel (based on lab 81-mandelbrot-single)

    // Placeholder for pixel calculations
    let pixels: Vec<(u32, u32, Rgb<u8>)> = (0..image_height)
        .into_par_iter()
        .flat_map(|y| {
            (0..image_width).into_par_iter().map(move |x| {
                let re: f64 = x_min + (x as f64 / image_width as f64) * (x_max - x_min);
                let im: f64 = y_min + (y as f64 / image_height as f64) * (y_max - y_min);
                let c: Complex<f64> = Complex::new(re, im);

                let mut z: Complex<f64> = Complex::new(0., 0.);
                let mut i = 0;
                while i < max_iterations && z.norm_sqr() <= 4.0 {
                    z = z.powu(2) + c;
                    i += 1;
                }

                let pixel: Rgb<u8> = if i == max_iterations {
                    Rgb([0, 0, 0])
                } else {
                    Rgb([255, 255, 255])
                };
                (x, y, pixel)
            })
        })
        .collect();
    // Write pixels to image buffer
    for (x, y, pixel) in pixels {
        imgbuf.put_pixel(x, y, pixel);
    }

    let duration = start.elapsed();
    println!("Rendering time: {:?}", duration);

    std::fs::create_dir_all("./out").unwrap();
    imgbuf.save("./out/mandelbrot_multi.png").unwrap();
    println!("Image saved to ./out/mandelbrot_multi.png");
}
