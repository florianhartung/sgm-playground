#![no_std]

use core::ops::{Deref, DerefMut};

#[derive(Copy, Clone)]
struct Image<Data> {
    data: Data,
    width: usize,
    height: usize,
}

type ImageRef<'a> = Image<&'a [u8]>;
type ImageMut<'a> = Image<&'a mut [u8]>;

impl<Data: Deref<Target = [u8]>> Image<Data> {
    pub fn dimensions(&self) -> (usize, usize) {
        (self.width, self.height)
    }
}

impl<Data: Deref<Target = [u8]>> Image<Data> {
    pub fn get_pixel(&self, x: usize, y: usize) -> Option<u8> {
        let index = y.checked_mul(self.width).unwrap().checked_add(x).unwrap();
        self.data.get(index).copied()
    }
}

impl<Data: DerefMut<Target = [u8]>> Image<Data> {
    pub fn get_pixel_mut(&mut self, x: usize, y: usize) -> Option<&mut u8> {
        let index = y.checked_mul(self.width).unwrap().checked_add(x).unwrap();
        self.data.get_mut(index)
    }
}

/// Grayscale SGM
///
/// Inputs are `left` and `right`. All other `&mut ...` are outputs and their initial states are
/// never read.
pub fn compute(
    left: &mut [u8],
    right: &mut [u8],
    left_disparity: &mut [u8],
    right_disparity: &mut [u8],
    width: usize,
    height: usize,
    buffer: &mut [u8],
) {
    let size = width
        .checked_mul(height)
        .expect("size does not overflow usize");
    assert_eq!(left.len(), size);
    assert_eq!(right.len(), size);
    assert_eq!(left_disparity.len(), size);

    assert_eq!(right_disparity.len(), size);
    assert_eq!(buffer.len(), size);

    // Transform left "in-place"
    rank_transformation(
        ImageRef {
            data: left,
            width,
            height,
        },
        ImageMut {
            data: buffer,
            width,
            height,
        },
    );
    let (left, buffer) = (buffer, left);

    // Transform right "in-place"
    rank_transformation(
        ImageRef {
            data: right,
            width,
            height,
        },
        ImageMut {
            data: buffer,
            width,
            height,
        },
    );

    left_disparity.copy_from_slice(left);

    // todo!()
}

fn rank_transformation(image: ImageRef, mut result: ImageMut) {
    const KERNEL_SIZE: usize = 5;
    const KERNEL_MIDPOINT: usize = KERNEL_SIZE.div_ceil(2) - 1;

    assert_eq!(image.dimensions(), result.dimensions());
    let (width, height) = image.dimensions();

    // TODO: Only fill edges
    result.data.fill(0);

    for x_start in 0..(width - KERNEL_SIZE) {
        for y_start in 0..(height - KERNEL_SIZE) {
            let mid_pixel_value = image
                .get_pixel(x_start + KERNEL_MIDPOINT, y_start + KERNEL_MIDPOINT)
                .unwrap();

            let kernel_mid_pixel = result
                .get_pixel_mut(x_start + KERNEL_MIDPOINT, y_start + KERNEL_MIDPOINT)
                .unwrap();
            *kernel_mid_pixel = 0;

            for dx in 0..KERNEL_SIZE {
                for dy in 0..KERNEL_SIZE {
                    if dx == KERNEL_MIDPOINT && dy == KERNEL_MIDPOINT {
                        continue;
                    }

                    let current_pixel_value = image.get_pixel(x_start + dx, y_start + dy).unwrap();
                    if current_pixel_value < mid_pixel_value {
                        *kernel_mid_pixel += 10;
                    }
                }
            }
        }
    }
}
