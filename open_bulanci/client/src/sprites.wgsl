@group(0) @binding(0) var atlas: texture_2d<f32>;
@group(1) @binding(0) var background: texture_2d<f32>;

struct Vertex {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
    @location(1) @interpolate(flat) tint: vec4f,
    @location(2) disc: vec2f,
    @location(3) @interpolate(flat) shape: u32,
    @location(4) @interpolate(flat) bounds: vec4f,
}

const GLYPH = 3u;

const corners = array<vec2f, 4>(
    vec2f(0,0), vec2f(1,0), vec2f(0,1), vec2f(1,1)
);

fn clip(p: vec2f) -> vec4f {
    return vec4f(p * vec2f(2,-2) + vec2f(-1,1), 0, 1);
}

@vertex
fn quad(@builtin(vertex_index) vertex: u32,
        @location(0) origin: vec2f, @location(1) across: vec2f,
        @location(2) down: vec2f, @location(3) region: vec4f,
        @location(4) tint: vec4f, @location(5) shape: u32) -> Vertex {
    let c = corners[vertex];
    let position = (origin + c.x * across + c.y * down) / vec2f(800,600);
    var uv = region.xy + c * region.zw;
    if shape == GLYPH {
        let step = region.zw / (vec2f(across.x, down.y) - 2.0);
        uv += (c * 2.0 - 1.0) * step;
    }
    let disc = select(vec2f(0.0), c * 2.0 - 1.0, shape == 2u);
    return Vertex(clip(position), uv, tint, disc, shape, vec4f(region.xy, region.xy + region.zw));
}

fn glyph_sample(p: vec2i, bounds: vec4f) -> vec4f {
    if any(p < vec2i(bounds.xy)) || any(p >= vec2i(bounds.zw)) {
        return vec4f(0.0);
    }
    let c = textureLoad(atlas, p, 0);
    return vec4f(c.rgb * c.a, c.a);
}

fn glyph(v: Vertex, width: vec2f) -> vec4f {
    let start = v.uv - width * 0.5;
    let p = vec2i(floor(start));
    let weight = saturate((fract(start) + width - 1.0) / width);
    let upper = mix(glyph_sample(p, v.bounds),
                    glyph_sample(p + vec2i(1, 0), v.bounds), weight.x);
    let lower = mix(glyph_sample(p + vec2i(0, 1), v.bounds),
                    glyph_sample(p + vec2i(1, 1), v.bounds), weight.x);
    return mix(upper, lower, weight.y) * vec4f(v.tint.rgb, 1.0) * v.tint.a;
}

fn blend(v: Vertex, filter_text: bool) -> vec4f {
    let width = fwidth(v.uv);
    if v.shape == GLYPH {
        if filter_text && textureDimensions(background).x % 800u != 0u {
            return glyph(v, width);
        }
        if any(v.uv < v.bounds.xy) || any(v.uv >= v.bounds.zw) {
            discard;
        }
    }
    if dot(v.disc, v.disc) > 1.0 {
        discard;
    }
    if (v.shape & 0x01000000u) != 0u {
        let opacity = vec3i((vec3u(v.shape) >> vec3u(16, 8, 0)) & vec3u(255));
        let previous = textureLoad(background, vec2i(v.position.xy), 0);
        let dst = vec3i(round(previous.rgb * 255.0));
        let src = vec3i(round(v.tint.rgb * 255.0));
        let color = src + (dst - src) * (vec3i(255) - opacity) / vec3i(255);
        return vec4f(vec3f(color) / 255.0, 1.0);
    }
    let texel = textureLoad(atlas, vec2i(floor(v.uv)), 0);
    if texel.a == 0.0 {
        discard;
    }
    if texel.a == 1.0 && all(v.tint == vec4f(1.0)) {
        return texel;
    }
    let pixel = vec4i(round(texel * 255.0));
    let tint = vec4i(round(v.tint * 255.0));
    let alpha = pixel.a + tint.a - 255;
    if alpha <= 0 {
        discard;
    }
    let src = pixel.rgb * tint.rgb / vec3i(255);
    if alpha == 255 {
        return vec4f(vec3f(src) / 255.0, 1.0);
    }
    let previous = textureLoad(background, vec2i(v.position.xy), 0);
    let dst = vec3i(round(previous.rgb * 255.0));
    let fill = v.shape == 1u || v.shape == 2u;
    let base = select(dst, src, fill);
    let change = select((src - dst) * alpha, (dst - src) * (255 - alpha), fill);
    let color = base + change / vec3i(255);
    return vec4f(vec3f(color) / 255.0, 1.0);
}

@fragment
fn sprite(v: Vertex) -> @location(0) vec4f {
    return blend(v, true);
}

@fragment
fn sprite_rgb565(v: Vertex) -> @location(0) vec4f {
    let rgb = vec3i(round(blend(v, false).rgb * 255.0)) & vec3i(248, 252, 248);
    return vec4f(vec3f(rgb) / 255.0, 1.0);
}

@vertex
fn screen(@builtin(vertex_index) vertex: u32) -> Vertex {
    let c = corners[vertex];
    return Vertex(clip(c), c * vec2f(textureDimensions(atlas)), vec4f(1.0), vec2f(0.0), 0u, vec4f(0.0));
}

fn screen_color(uv: vec2f) -> vec4f {
    let size = fwidth(uv);
    if all(size <= vec2f(1.0)) {
        return textureLoad(atlas, vec2i(uv), 0);
    }
    let half_pixel = min(0.5 * size, vec2f(2.0));
    let first = max(uv - half_pixel, vec2f(0.0));
    let last = min(uv + half_pixel, vec2f(textureDimensions(atlas)));
    let end = vec2i(ceil(last));
    var total = vec4f(0.0);
    for (var y = i32(first.y); y < end.y; y++) {
        let height = min(last.y, f32(y + 1)) - max(first.y, f32(y));
        for (var x = i32(first.x); x < end.x; x++) {
            let width = min(last.x, f32(x + 1)) - max(first.x, f32(x));
            total += textureLoad(atlas, vec2i(x, y), 0) * (width * height);
        }
    }
    let area = last - first;
    return total / (area.x * area.y);
}

@fragment
fn present(v: Vertex) -> @location(0) vec4f {
    return screen_color(v.uv);
}

@fragment
fn present_srgb(v: Vertex) -> @location(0) vec4f {
    let c = screen_color(v.uv).rgb;
    let linear = select(pow((c + 0.055) / 1.055, vec3f(2.4)), c / 12.92, c <= vec3f(0.04045));
    return vec4f(linear, 1.0);
}
