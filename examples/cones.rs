use std::{error::Error, fs::OpenOptions, iter, path::Path};

use image::{GrayImage, ImageBuffer, ImageFormat};

fn main() -> Result<(), Box<dyn Error>> {
    let dataset_base = Path::new("./datasets/cones-ppm-2-downscaled/cones/dummy-file");

    println!("{:?}", dataset_base.with_file_name("im2.pgm"));

    let mut left_image = image::open(&dataset_base.with_file_name("im2.pgm"))?.into_luma8();
    let mut right_image = image::open(&dataset_base.with_file_name("im6.pgm"))?.into_luma8();
    let _left_disparity_expected =
        image::open(&dataset_base.with_file_name("disp2.pgm"))?.into_luma8();
    let _right_disparity_expected =
        image::open(&dataset_base.with_file_name("disp6.pgm"))?.into_luma8();

    let (width, height) = left_image.dimensions();
    assert_eq!(left_image.dimensions(), right_image.dimensions());
    assert_eq!(left_image.dimensions(), right_image.dimensions());

    let mut left_disparity_actual: GrayImage = ImageBuffer::new(width, height);
    let mut right_disparity_actual: GrayImage = ImageBuffer::new(width, height);
    let mut buffer: GrayImage = ImageBuffer::new(width, height);

    sgm::compute(
        &mut left_image,
        &mut right_image,
        &mut left_disparity_actual,
        &mut right_disparity_actual,
        usize::try_from(width).unwrap(),
        usize::try_from(height).unwrap(),
        &mut buffer,
    );

    left_image.write_to(
        &mut OpenOptions::new()
            .write(true)
            .create(true)
            .open("left_disparity.pgm")?,
        ImageFormat::Pnm,
    )?;

    Ok(())
}
