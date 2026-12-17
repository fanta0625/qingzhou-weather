fn premultiply(color: vec4<f32>) -> vec4<f32> {
    return vec4(color.xyz * color.a, color.a);
}

fn unpack_color(data: vec2<u32>) -> vec4<f32> {
    return premultiply(unpack_u32(data));
}

fn unpack_u32(data: vec2<u32>) -> vec4<f32> {
    let rg: vec2<f32> = unpack_half_pair(data.x);
    let ba: vec2<f32> = unpack_half_pair(data.y);

    return vec4<f32>(rg.y, rg.x, ba.y, ba.x);
}

// Decode binary16 without requiring SHADER_FLOAT16_IN_FLOAT32.
// Shift the fraction into the binary32 mantissa and rebias normal exponents.
fn decode_half(bits: u32) -> f32 {
    let sign = (bits & 0x8000u) << 16u;
    let magnitude = bits & 0x7fffu;
    if magnitude < 0x0400u {
        // Subnormals and signed zero are integer multiples of 2^-24.
        let value = f32(magnitude) * (1.0 / 16777216.0);
        return bitcast<f32>(sign | bitcast<u32>(value));
    }
    let bias = select(112u, 224u, magnitude >= 0x7c00u);
    return bitcast<f32>(sign | ((magnitude << 13u) + (bias << 23u)));
}

fn unpack_half_pair(bits: u32) -> vec2<f32> {
    return vec2<f32>(decode_half(bits), decode_half(bits >> 16u));
}
