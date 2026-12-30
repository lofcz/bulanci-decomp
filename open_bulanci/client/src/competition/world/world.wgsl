struct Light {
    origin: vec4f,
    color: vec4f,
}

struct Scene {
    center: vec4f,
    right: vec4f,
    down: vec4f,
    eye: vec4f,
    focus: vec4f,
    ambient: vec4f,
    sun: vec4f,
    daylight: vec4f,
    sky: vec4f,
    haze: vec4f,
    shadow_uv: vec4f,
    lights: array<Light, 96>,
    tiles: array<vec4u, 160>,
}

@group(0) @binding(0) var<uniform> scene: Scene;
@group(0) @binding(1) var sunlight: texture_2d<f32>;
@group(0) @binding(2) var lamplight: texture_2d<f32>;
@group(1) @binding(0) var materials: texture_2d_array<f32>;
@group(1) @binding(1) var relief: texture_2d_array<f32>;
@group(1) @binding(2) var fabric: sampler;
@group(1) @binding(3) var base_sheet: texture_2d<f32>;
@group(1) @binding(4) var normal_sheet: texture_2d<f32>;
@group(1) @binding(5) var depth_sheet: texture_2d<f32>;

const midpoint = vec2f(400., 300.);
const up = vec3f(0.,0.,1.);

fn to_clip(p: vec2f) -> vec2f {
    return p * vec2f(2.,-2.) + vec2f(-1.,1.);
}

fn depth(p: vec3f) -> f32 {
    return 0.5 - dot(scene.eye.xyz, p - scene.center.xyz) / 65536.;
}

fn project(p: vec3f) -> vec2f {
    let v = p - scene.center.xyz;
    return midpoint + vec2f(dot(v,scene.right.xyz), dot(v,scene.down.xyz)) * scene.center.w;
}

fn clip(p: vec3f) -> vec4f {
    return vec4f(to_clip(project(p)/(midpoint*2.)),depth(p),1.);
}

fn sun_uv(p: vec3f) -> vec2f {
    let base = p.xy - p.z*scene.sun.xy/scene.sun.z;
    return base * scene.shadow_uv.xy + scene.shadow_uv.zw;
}

@vertex
fn sun_projection(@location(0) pos: vec3f) -> @builtin(position) vec4f {
    return vec4f(to_clip(sun_uv(pos)), max(0.,pos.z/510.), 1.);
}

@fragment
fn altitude(@builtin(position) p: vec4f) -> @location(0) vec4f {
    return vec4f(p.z);
}

@vertex
fn backdrop(@builtin(vertex_index) n:u32) -> @builtin(position) vec4f {
    let p = vec2f(f32((n<<1u)&2u), f32(n&2u));
    return vec4f(to_clip(p),1.,1.);
}

fn grain(p:vec2f) -> f32 {
    return fract(52.982 * fract(dot(p,vec2f(0.06711056,0.00583715))));
}

@fragment
fn sky(@builtin(position) pixel:vec4f) -> @location(0) vec4f {
    let uv = pixel.xy/midpoint - 1.;
    let mist = saturate(0.63+uv.y*0.39-0.18*dot(uv,uv));
    return vec4f(mix(scene.sky.rgb,scene.haze.rgb,mist)+(grain(pixel.xy)-0.5)/140.,1.);
}

fn sunshine(p:vec3f) -> f32 {
    let dim=textureDimensions(sunlight);
    let at = sun_uv(p)*vec2f(dim) - 0.5;
    let base = clamp(vec2i(floor(at)),vec2i(0),vec2i(dim)-2);
    let heights = vec4f(
        textureLoad(sunlight,base,0).r,
        textureLoad(sunlight,base+vec2i(1,0),0).r,
        textureLoad(sunlight,base+vec2i(0,1),0).r,
        textureLoad(sunlight,base+vec2i(1,1),0).r
    )*510.;
    let occlusion = smoothstep(vec4f(2.0),vec4f(7.5),heights-p.z);
    let fraction = fract(at);
    let row = mix(occlusion.xz,occlusion.yw,fraction.x);
    return 1.-mix(row.x,row.y,fraction.y);
}

struct Sprite {
    @builtin(position) pixel:vec4f,
    @location(0) pos:vec3f,
    @location(1) uv:vec2f,
    @location(2) disc:vec2f,
    @location(3) @interpolate(flat) tint:vec4f,
    @location(4) @interpolate(flat) kind:u32,
    @location(5) @interpolate(flat) flip:vec2f,
}

@vertex
fn billboard(@builtin(vertex_index) n:u32, @location(0) area:vec4f,
             @location(1) source:vec4f, @location(2) feet:vec3f,
             @location(3) color:vec4f, @location(4) kind:u32) -> Sprite {
    let c = vec2f(f32(n&1u),f32(n>>1u));
    let disc = c*2.-1.;
    var p = feet;
    if kind==2u {
        let reach = disc*area.xy;
        let right = scene.right.xy;
        p = feet + vec3f(right*reach.x+vec2f(-right.y,right.x)*reach.y, 0.65);
    } else if kind==3u {
        let reach = disc*area.xy;
        p = feet + scene.right.xyz*reach.x + scene.down.xyz*reach.y + scene.eye.xyz*12.;
    } else {
        let screen = area.xy + area.zw*c;
        let shift = (screen-project(feet))/scene.center.w;
        p = feet + scene.right.xyz*shift.x + scene.down.xyz*shift.y;
        p += scene.eye.xyz * max(0.65, (feet.z+0.65-p.z)/max(scene.eye.z,0.07));
    }
    return Sprite(clip(p),p,source.xy+source.zw*c,disc,color,kind,sign(area.zw));
}

struct Figure {
    @location(0) color:vec4f,
    @builtin(frag_depth) z:f32,
}

@fragment
fn figure(v:Sprite) -> Figure {
    let falloff=1.-dot(v.disc,v.disc);
    if v.kind==2u {
        let a = saturate(falloff);
        return Figure(vec4f(v.tint.rgb,v.tint.a*a*a),v.pixel.z);
    }
    if v.kind==3u {
        let a = max(0.,1.-length(v.disc));
        return Figure(vec4f(v.tint.rgb,v.tint.a*a*a*a),v.pixel.z);
    }
    let texel = vec2i(floor(v.uv));
    let dye = textureLoad(base_sheet,texel,0);
    var diffuse = dye*v.tint;
    if diffuse.a<=0. {
        discard;
    }
    var n = scene.eye.xyz;
    var p = v.pos;
    var gloss = 0.1;
    if v.kind==1u {
        let relief_normal = textureLoad(normal_sheet,texel,0).rgb*2.-1.;
        let channels = textureLoad(depth_sheet,texel,0).rgb;
        diffuse = vec4f(dye.rgb*mix(vec3f(1.),v.tint.rgb,channels.g),diffuse.a);
        gloss = 0.08+0.6*channels.b;
        n = normalize(scene.right.xyz*(relief_normal.x*v.flip.x)
                      -scene.down.xyz*(relief_normal.y*v.flip.y)
                      +scene.eye.xyz*relief_normal.z);
        p += scene.eye.xyz*channels.r*12.;
    }
    let lit=illuminate(p,n,v.pixel.xy,diffuse.rgb,gloss);
    let color=mix(diffuse.rgb,lit,select(0.55,0.87,v.kind==1u));
    return Figure(vec4f(color,diffuse.a),depth(p));
}

fn specular(n:vec3f,l:vec3f) -> f32 {
    let h = l + scene.eye.xyz;
    let power = saturate(dot(n,h)*inverseSqrt(max(0.001,dot(h,h))));
    let p2 = power*power;
    let p4 = p2*p2;
    let p8 = p4*p4;
    return p8*p8*p8;
}

fn illuminate(p:vec3f, n:vec3f, pixel:vec2f, pigment:vec3f, gloss:f32) -> vec3f {
    let side = max(0.,dot(n,scene.sun.xyz));
    let sun = scene.daylight.rgb*sunshine(p+n*1.25);
    let ambient = scene.ambient.rgb * (0.78+0.22*n.z);
    var diffuse = ambient + sun*side;
    var shine = sun * specular(n,scene.sun.xyz);
    let slot = vec2u(pixel/vec2f(80.,75.));
    let tile = (slot.x + slot.y*10u)*2u;
    for (var j=0u; j<8u; j++) {
        let handle = scene.tiles[tile+j/4u][j%4u];
        if handle==0u {
            break;
        }
        let index = handle-1u;
        let light = scene.lights[index];
        let ray = light.origin.xyz - p;
        let radius = light.origin.w;
        let d2 = max(0.001,dot(ray,ray));
        if d2>=radius*radius {
            continue;
        }
        let d = sqrt(d2);
        let l = ray/d;
        let falloff = 1.-d/radius;
        let heat = light.color.rgb*light.color.w*falloff*falloff*visible(index,-ray,d,radius);
        diffuse += heat * (0.36+1.24*max(0.,dot(n,l)));
        shine += heat*specular(n,l);
    }
    let rim = 1.-abs(dot(n,scene.eye.xyz));
    let color = pigment*diffuse + gloss*(shine + rim*rim*scene.haze.rgb*0.32);
    let bright = max(vec3f(0.),color-0.8);
    return min(color,vec3f(0.8)) + bright/(1.+bright*3.1);
}

struct Surface {
    @builtin(position) pixel:vec4f,
    @location(0) pos:vec3f,
    @location(1) normal:vec3f,
    @location(2) uv:vec2f,
    @location(3) tint:vec4f,
    @location(4) @interpolate(flat) kind:u32,
}

@vertex
fn mesh(@location(0) pos:vec3f,@location(1) n:vec3f,@location(2) uv:vec2f,
        @location(3) color:vec4f,@location(4) kind:u32) -> Surface {
    return Surface(clip(pos),pos,n,uv,color,kind);
}

fn speckles(uv:vec2f)->f32 {
    let cell = uv*5.25;
    let center = floor(cell);
    let shift = vec2f(grain(center),grain(center.yx+0.7))*0.54;
    let d = fract(cell)-shift-0.23;
    let r = 0.118+0.105*grain(center+0.47);
    return 1.-smoothstep(r-0.038,r+0.038,length(d));
}

@fragment
fn surface(v:Surface) -> @location(0) vec4f {
    let dx = dpdx(v.uv);
    let dy = dpdy(v.uv);
    let sight = v.pos-scene.focus.xyz;
    let focus = v.pixel.xy-project(scene.focus.xyz)+vec2f(0.,scene.center.w*14.);
    if sight.z>8. && dot(sight,scene.eye.xyz)>14. &&
       dot(focus,focus)<scene.focus.w*scene.focus.w {
        let border = dot(focus,focus)/(scene.focus.w*scene.focus.w);
        if smoothstep(0.43,1.,border)<grain(v.pixel.xy) {
            discard;
        }
    }
    var n = normalize(v.normal);
    var base = v.tint.rgb;
    var gloss = 0.065;
    if v.kind<10u {
        let tile = i32(v.kind);
        base *= textureSampleGrad(materials,fabric,v.uv,tile,dx,dy).rgb;
        let detail = textureSampleGrad(relief,fabric,v.uv,tile,dx,dy).rgb*2.-1.;
        let axis = select(up,vec3f(0.,-sign(n.z),0.),abs(n.z)>0.75);
        let tangent = normalize(cross(n,axis));
        let bitangent = cross(tangent,n);
        n = normalize(n*detail.z + (detail.x*tangent+detail.y*bitangent)*0.82);
        if v.kind==2u || v.kind==3u || v.kind==7u {
            gloss=0.32;
        }
    } else if v.kind==11u {
        base = mix(base,vec3f(1.,0.965,0.89),speckles(v.uv));
        gloss=0.78;
    } else if v.kind>=16u {
        let light = scene.lights[v.kind-16u];
        if light.color.w>0. {
            return vec4f(mix(light.color.rgb,vec3f(1.),0.55),1.);
        }
        base=vec3f(0.18,0.145,0.12);
        gloss=0.05;
    }
    let rgb = illuminate(v.pos,n,v.pixel.xy,base,gloss);
    return vec4f(rgb,1.);
}

fn visible(index:u32, ray:vec3f, distance:f32, radius:f32) -> f32 {
    if index>=64u {
        return 1.;
    }
    let folded = ray/max(0.001,dot(abs(ray),vec3f(1.)));
    let quadrant = select(vec2f(-1.),vec2f(1.),folded.xy>=vec2f(0.));
    let oct = select(folded.xy,(1.-abs(folded.yx))*quadrant,ray.z>0.);
    let at = (oct+1.)*24. - 0.5;
    let base = clamp(vec2i(floor(at)),vec2i(0),vec2i(46))+
        vec2i(i32(index%8u),i32(index/8u))*48;
    let blockers = vec4f(
        textureLoad(lamplight,base,0).r,
        textureLoad(lamplight,base+vec2i(1,0),0).r,
        textureLoad(lamplight,base+vec2i(0,1),0).r,
        textureLoad(lamplight,base+vec2i(1,1),0).r
    )*radius;
    let edge = 2.+distance*0.03;
    let occlusion = smoothstep(vec4f(edge),vec4f(edge*2.),distance-blockers);
    let fraction = fract(at);
    let row = mix(occlusion.xz,occlusion.yw,fraction.x);
    return 1.-mix(row.x,row.y,fraction.y);
}
