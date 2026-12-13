use criterion::{black_box, criterion_group, criterion_main, Criterion};
use jpeg_compressor_rs::color::BlockPlane;
use jpeg_compressor_rs::dct::{dct_8x8_scalar, dct_8x8_simd, transform_and_quantize_plane};
use jpeg_compressor_rs::quant::QuantTables;
use jpeg_compressor_rs::DctMode;

fn make_synthetic_block() -> [f32; 64] {
    let mut block = [0.0f32; 64];
    for (i, val) in block.iter_mut().enumerate() {
        *val = ((i * 17) % 256) as f32 - 128.0;
    }
    block
}

fn make_1080p_plane() -> BlockPlane {
    let blocks_w = 1920 / 8;
    let blocks_h = 1080 / 8;
    let base = make_synthetic_block();
    BlockPlane {
        blocks: vec![base; blocks_w * blocks_h],
        blocks_w,
        blocks_h,
    }
}

fn bench_dct_block(c: &mut Criterion) {
    let base = make_synthetic_block();
    let mut group = c.benchmark_group("dct_8x8_block");

    group.bench_function("scalar", |b| {
        b.iter(|| {
            let mut blk = black_box(base);
            dct_8x8_scalar(&mut blk);
            black_box(blk)
        });
    });

    group.bench_function("simd", |b| {
        b.iter(|| {
            let mut blk = black_box(base);
            dct_8x8_simd(&mut blk);
            black_box(blk)
        });
    });

    group.finish();
}

fn bench_plane_1080p(c: &mut Criterion) {
    let plane = make_1080p_plane();
    let quant = match QuantTables::from_quality(75) {
        Ok(q) => q,
        Err(err) => panic!("invalid quality: {err}"),
    };

    let single_pool = match rayon::ThreadPoolBuilder::new().num_threads(1).build() {
        Ok(pool) => pool,
        Err(err) => panic!("failed to build rayon pool: {err}"),
    };

    let mut group = c.benchmark_group("transform_and_quantize_1080p");

    group.bench_function("scalar_1t", |b| {
        b.iter(|| {
            single_pool.install(|| {
                let out = transform_and_quantize_plane(
                    black_box(&plane),
                    black_box(&quant.luma_recip),
                    DctMode::Scalar,
                );
                black_box(out)
            })
        });
    });

    group.bench_function("simd_1t", |b| {
        b.iter(|| {
            single_pool.install(|| {
                let out = transform_and_quantize_plane(
                    black_box(&plane),
                    black_box(&quant.luma_recip),
                    DctMode::Simd,
                );
                black_box(out)
            })
        });
    });

    group.bench_function("scalar_mt", |b| {
        b.iter(|| {
            let out = transform_and_quantize_plane(
                black_box(&plane),
                black_box(&quant.luma_recip),
                DctMode::Scalar,
            );
            black_box(out)
        });
    });

    group.bench_function("simd_mt", |b| {
        b.iter(|| {
            let out = transform_and_quantize_plane(
                black_box(&plane),
                black_box(&quant.luma_recip),
                DctMode::Simd,
            );
            black_box(out)
        });
    });

    group.finish();
}

criterion_group!(benches, bench_dct_block, bench_plane_1080p);
criterion_main!(benches);
