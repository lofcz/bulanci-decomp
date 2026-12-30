@group(0) @binding(0) var atlas: texture_2d<f32>;

struct Vertex {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
    @location(1) tint: vec4f,
    @location(2) disc: vec2f,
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
        @location(4) tint: vec4f, @location(5) circle: u32) -> Vertex {
    let c = corners[vertex];
    let position = (origin + c.x * across + c.y * down) / vec2f(800,600);
    let uv = region.xy + c * region.zw;
    return Vertex(clip(position), uv, tint, (c * 2.0 - 1.0) * f32(circle));
}

@fragment
fn sprite(v: Vertex) -> @location(0) vec4f {
    if dot(v.disc, v.disc) > 1.0 {
        discard;
    }
    return textureLoad(atlas, vec2i(floor(v.uv)), 0) * v.tint;
}

@vertex
fn screen(@builtin(vertex_index) vertex: u32) -> Vertex {
    let c = corners[vertex];
    return Vertex(clip(c), c * vec2f(textureDimensions(atlas)), vec4f(1.0), vec2f(0.0));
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
