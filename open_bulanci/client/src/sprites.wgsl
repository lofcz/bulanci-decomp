@group(0) @binding(0) var atlas: texture_2d<f32>;
@group(1) @binding(0) var background: texture_2d<f32>;

struct Vertex {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
    @location(1) @interpolate(flat) tint: vec4f,
    @location(2) disc: vec2f,
    @location(3) @interpolate(flat) shape: u32,
}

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
    let uv = region.xy + c * region.zw;
    let disc = select(vec2f(0.0), c * 2.0 - 1.0, shape == 2u);
    return Vertex(clip(position), uv, tint, disc, shape);
}

fn blend(v: Vertex) -> vec4f {
    if dot(v.disc, v.disc) > 1.0 {
        discard;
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
    let fill = v.shape != 0u;
    let base = select(dst, src, fill);
    let change = select((src - dst) * alpha, (dst - src) * (255 - alpha), fill);
    let color = base + change / vec3i(255);
    return vec4f(vec3f(color) / 255.0, 1.0);
}

@fragment
fn sprite(v: Vertex) -> @location(0) vec4f {
    return blend(v);
}

@fragment
fn sprite_rgb565(v: Vertex) -> @location(0) vec4f {
    let rgb = vec3i(round(blend(v).rgb * 255.0)) & vec3i(248, 252, 248);
    return vec4f(vec3f(rgb) / 255.0, 1.0);
}

@vertex
fn screen(@builtin(vertex_index) vertex: u32) -> Vertex {
    let c = corners[vertex];
    return Vertex(clip(c), c * vec2f(textureDimensions(atlas)), vec4f(1.0), vec2f(0.0), 0u);
}

@fragment
fn present(v: Vertex) -> @location(0) vec4f {
    return textureLoad(atlas, vec2i(v.uv), 0);
}

@fragment
fn present_srgb(v: Vertex) -> @location(0) vec4f {
    let c = textureLoad(atlas, vec2i(v.uv), 0).rgb;
    let linear = select(pow((c + 0.055) / 1.055, vec3f(2.4)), c / 12.92, c <= vec3f(0.04045));
    return vec4f(linear, 1.0);
}
