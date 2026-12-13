use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use tempfile::TempDir;

fn assets_bmp_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/bmp_source")
}

fn run_cli(args: &[&str]) -> std::process::Output {
    let output = Command::new(env!("CARGO_BIN_EXE_jpeg-rust"))
        .args(args)
        .output()
        .expect("failed to execute jpeg-rust binary");
    assert!(
        output.status.success(),
        "jpeg-rust failed with status {:?}\nstdout: {}\nstderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn compute_psnr_rgb(orig: &[u8], decoded: &[u8]) -> f64 {
    assert_eq!(orig.len(), decoded.len(), "pixel buffer length mismatch");
    let mse: f64 = orig
        .iter()
        .zip(decoded.iter())
        .map(|(&a, &b)| {
            let diff = f64::from(a) - f64::from(b);
            diff * diff
        })
        .sum::<f64>()
        / (orig.len() as f64);

    if mse == 0.0 {
        f64::INFINITY
    } else {
        10.0 * (255.0_f64 * 255.0_f64 / mse).log10()
    }
}

#[test]
fn req05_real_jfif_decode_and_psnr_monotonicity() {
    let tmp = TempDir::new().expect("tempdir");
    let bmp_dir = assets_bmp_dir();

    for name in ["cano.bmp", "colors.bmp", "sorvete.bmp"] {
        let bmp_path = bmp_dir.join(name);
        let orig = image::open(&bmp_path)
            .unwrap_or_else(|e| panic!("failed to open {}: {e}", bmp_path.display()))
            .to_rgb8();
        let (orig_w, orig_h) = orig.dimensions();
        let orig_bytes = orig.as_raw();

        let mut psnrs_420 = Vec::new();
        let mut sizes_420 = Vec::new();

        for quality in [25u8, 50, 75] {
            let jpg_path = tmp.path().join(format!("{name}_q{quality}_420.jpg"));
            let q_str = quality.to_string();
            run_cli(&[
                "-i",
                bmp_path.to_str().unwrap(),
                "-o",
                jpg_path.to_str().unwrap(),
                "-q",
                &q_str,
                "-s",
                "420",
                "--quiet",
            ]);

            let file_size = fs::metadata(&jpg_path).expect("metadata").len();
            let decoded = image::open(&jpg_path)
                .unwrap_or_else(|e| panic!("failed to decode {}: {e}", jpg_path.display()))
                .to_rgb8();
            assert_eq!(
                decoded.dimensions(),
                (orig_w, orig_h),
                "dimension mismatch for {name} q={quality} 4:2:0"
            );

            let psnr = compute_psnr_rgb(orig_bytes, decoded.as_raw());
            println!("{name} q={quality} 4:2:0 -> size={file_size} B, PSNR={psnr:.2} dB");
            psnrs_420.push(psnr);
            sizes_420.push(file_size);
        }

        assert!(
            psnrs_420[2] >= 30.0,
            "{name} q=75 4:2:0 PSNR {:.2} dB < 30.0 dB",
            psnrs_420[2]
        );
        assert!(
            psnrs_420[2] > psnrs_420[1] && psnrs_420[1] > psnrs_420[0],
            "{name} PSNR not strictly monotonic: {:?}",
            psnrs_420
        );
        assert!(
            sizes_420[2] > sizes_420[1] && sizes_420[1] > sizes_420[0],
            "{name} file size not strictly monotonic: {:?}",
            sizes_420
        );

        let jpg_444 = tmp.path().join(format!("{name}_q75_444.jpg"));
        run_cli(&[
            "-i",
            bmp_path.to_str().unwrap(),
            "-o",
            jpg_444.to_str().unwrap(),
            "-q",
            "75",
            "-s",
            "444",
            "--quiet",
        ]);
        let size_444 = fs::metadata(&jpg_444).expect("metadata").len();
        let decoded_444 = image::open(&jpg_444)
            .unwrap_or_else(|e| panic!("failed to decode {}: {e}", jpg_444.display()))
            .to_rgb8();
        assert_eq!(decoded_444.dimensions(), (orig_w, orig_h));
        let psnr_444 = compute_psnr_rgb(orig_bytes, decoded_444.as_raw());
        println!("{name} q=75 4:4:4 -> size={size_444} B, PSNR={psnr_444:.2} dB");
        assert!(
            psnr_444 >= 30.0,
            "{name} q=75 4:4:4 PSNR {psnr_444:.2} dB < 30.0 dB"
        );
    }
}

#[test]
fn req02_odd_dimensions_and_png_input() {
    let tmp = TempDir::new().expect("tempdir");

    for (w, h) in [(17u32, 23u32), (333, 199), (1, 1)] {
        let mut img = image::RgbImage::new(w, h);
        for (x, y, px) in img.enumerate_pixels_mut() {
            *px = image::Rgb([
                ((x * 37 + y * 13) % 256) as u8,
                ((x * 19 + y * 53) % 256) as u8,
                ((x * 7 + y * 97) % 256) as u8,
            ]);
        }

        let png_path = tmp.path().join(format!("synth_{w}x{h}.png"));
        img.save(&png_path).expect("save synthetic png");

        for sub in ["420", "444"] {
            let jpg_path = tmp.path().join(format!("synth_{w}x{h}_{sub}.jpg"));
            run_cli(&[
                "-i",
                png_path.to_str().unwrap(),
                "-o",
                jpg_path.to_str().unwrap(),
                "-q",
                "75",
                "-s",
                sub,
                "--quiet",
            ]);

            let decoded = image::open(&jpg_path)
                .unwrap_or_else(|e| panic!("failed to decode {w}x{h} ({sub}): {e}"))
                .to_rgb8();
            assert_eq!(
                decoded.dimensions(),
                (w, h),
                "unpadded dimensions mismatch for {w}x{h} ({sub})"
            );
        }
    }
}

#[test]
fn req06_legacy_bin_jhff_header_and_segments() {
    let tmp = TempDir::new().expect("tempdir");
    let bmp_path = assets_bmp_dir().join("cano.bmp");
    let jpg_path = tmp.path().join("cano.jpg");
    let bin_path = tmp.path().join("cano.bin");

    let output = run_cli(&[
        "-i",
        bmp_path.to_str().unwrap(),
        "-o",
        jpg_path.to_str().unwrap(),
        "-q",
        "75",
        "--legacy-bin",
        bin_path.to_str().unwrap(),
        "--quiet",
    ]);
    assert!(
        output.stdout.is_empty(),
        "expected empty stdout with --quiet, got: {}",
        String::from_utf8_lossy(&output.stdout)
    );

    let bytes = fs::read(&bin_path).expect("read cano.bin");
    assert!(bytes.len() >= 32, "JHFF file shorter than 32-byte header");
    assert_eq!(&bytes[0..4], b"JHFF");

    let read_u32 = |offset: usize| -> u32 {
        u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
    };
    let width = read_u32(4);
    let height = read_u32(8);
    let num_blocks_y = read_u32(12);
    let num_blocks_chr = read_u32(16);
    let len_y = read_u32(20) as usize;
    let len_cb = read_u32(24) as usize;
    let len_cr = read_u32(28) as usize;

    assert_eq!(width, 512);
    assert_eq!(height, 512);
    assert_eq!(num_blocks_y, 4096);
    assert_eq!(num_blocks_chr, 1024);
    assert_eq!(32 + len_y + len_cb + len_cr, bytes.len());
}
