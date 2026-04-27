use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use std::hint::black_box;
use xsd_rs::value::{Base64Binary, Base64BinaryBuf, HexBinary, HexBinaryBuf};

const SIZES: [usize; 4] = [16, 256, 4096, 65536];

fn make_payload(n: usize) -> Vec<u8> {
    (0..n).map(|i| (i as u8).wrapping_mul(17).wrapping_add(3)).collect()
}

fn bench_base64_decode(c: &mut Criterion) {
    let mut group = c.benchmark_group("base64/decode");
    for &n in &SIZES {
        let payload = make_payload(n);
        let encoded = Base64Binary::new(&payload).to_string();
        group.throughput(Throughput::Bytes(encoded.len() as u64));
        group.bench_with_input(BenchmarkId::from_parameter(n), &encoded, |b, src| {
            b.iter(|| Base64BinaryBuf::decode(black_box(src.as_bytes())).unwrap());
        });
    }
    group.finish();
}

fn bench_base64_encode(c: &mut Criterion) {
    let mut group = c.benchmark_group("base64/encode");
    for &n in &SIZES {
        let payload = make_payload(n);
        group.throughput(Throughput::Bytes(payload.len() as u64));
        group.bench_with_input(BenchmarkId::from_parameter(n), &payload, |b, src| {
            b.iter(|| Base64Binary::new(black_box(src)).to_string());
        });
    }
    group.finish();
}

fn bench_hex_decode(c: &mut Criterion) {
    let mut group = c.benchmark_group("hex/decode");
    for &n in &SIZES {
        let payload = make_payload(n);
        let encoded = HexBinary::new(&payload).to_string();
        group.throughput(Throughput::Bytes(encoded.len() as u64));
        group.bench_with_input(BenchmarkId::from_parameter(n), &encoded, |b, src| {
            b.iter(|| HexBinaryBuf::decode(black_box(src.as_bytes())).unwrap());
        });
    }
    group.finish();
}

fn bench_hex_encode(c: &mut Criterion) {
    let mut group = c.benchmark_group("hex/encode");
    for &n in &SIZES {
        let payload = make_payload(n);
        group.throughput(Throughput::Bytes(payload.len() as u64));
        group.bench_with_input(BenchmarkId::from_parameter(n), &payload, |b, src| {
            b.iter(|| HexBinary::new(black_box(src)).to_string());
        });
    }
    group.finish();
}

criterion_group!(benches, bench_base64_decode, bench_base64_encode, bench_hex_decode, bench_hex_encode);
criterion_main!(benches);
