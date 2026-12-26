use model::Hash;
use rustix::thread::{CpuSet, sched_getaffinity, sched_setaffinity};
use store::Avif;

use super::super::copy::Copy;

#[test]
fn a_copy_has_the_same_bytes_however_many_cores_there_are() {
    let make = || {
        let full = image::RgbaImage::from_fn(600, 400, |x, y| {
            let [red, green, ..] = (x * y).to_le_bytes();
            image::Rgba([red, green, 90, 255])
        });
        let recipe = Avif { source: Hash::of(b""), read: 600, width: 500, quality: 50.0, speed: 10 };
        Copy::of((600, 400), 500).encode(&full, &recipe).unwrap()
    };
    // The system answers for the thread that asks.
    let alone = std::thread::spawn(move || {
        let all = sched_getaffinity(None).unwrap();
        let mut one = CpuSet::new();
        one.set((0..CpuSet::MAX_CPU).find(|at| all.is_set(*at)).unwrap());
        sched_setaffinity(None, &one).unwrap();
        make()
    });
    assert_eq!(alone.join().unwrap(), make());
}
