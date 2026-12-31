struct Light {
    origin: vec4f,
    color: vec4f,
}

struct Deck {
    lo:vec4f,
    hi:vec4f,
}

struct Scene {
    center: vec4f,
    right: vec4f,
    down: vec4f,
    eye: vec4f,
    focus: vec4f,
    exposure: vec4f,
    ambient: vec4f,
    sun: vec4f,
    daylight: vec4f,
    sky: vec4f,
    haze: vec4f,
    shadow_uv: vec4f,
    bounds: vec4f,
    zone: vec4f,
    next_zone: vec4f,
    motion: vec4f,
    raster: vec4f,
    lights: array<Light, 96>,
    tiles: array<vec4u, 160>,
    coverage:array<vec4u,160>,
    clearings:array<vec4f,100>,
    lens:vec4f,
    decks:array<Deck,24>,
}

@group(0) @binding(0) var<uniform> scene: Scene;
@group(0) @binding(1) var sunlight: texture_2d<f32>;
@group(0) @binding(2) var lamplight: texture_2d<f32>;
@group(0) @binding(3) var contacts: texture_2d<f32>;
@group(0) @binding(4) var artwork: texture_2d_array<f32>;
@group(0) @binding(5) var currents: texture_2d<f32>;
@group(1) @binding(0) var materials: texture_2d_array<f32>;
@group(1) @binding(1) var relief: texture_2d_array<f32>;
@group(1) @binding(2) var fabric: sampler;
@group(1) @binding(3) var base_sheet: texture_2d<f32>;
@group(1) @binding(4) var normal_sheet: texture_2d<f32>;
@group(1) @binding(5) var depth_sheet: texture_2d<f32>;
@group(1) @binding(6) var portrait: sampler;

const midpoint = vec2f(400., 300.);
const up = vec3f(0.,0.,1.);

fn logical(p: vec2f) -> vec2f {
    return p * scene.raster.xy;
}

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

fn suspended(p:vec3f)->bool {
    if p.z<scene.focus.z+28. {
        return false;
    }
    for (var i=0u;i<u32(scene.lens.w);i++) {
        let deck=scene.decks[i];
        if all(p>=deck.lo.xyz) && all(p.xy<=deck.hi.xy) {
            return true;
        }
    }
    return false;
}

fn sun_uv(p: vec3f) -> vec2f {
    let base = p.xy - p.z*scene.sun.xy/scene.sun.z;
    return base * scene.shadow_uv.xy + scene.shadow_uv.zw;
}

struct Placement {
    @location(5) origin:vec3f,
    @location(6) size:vec3f,
    @location(7) angle:vec2f,
    @location(8) tint:vec4f,
}

fn rotate(p:vec3f, axis:vec2f) -> vec3f {
    return vec3f(axis*p.x+vec2f(-axis.y,axis.x)*p.y,p.z);
}

fn transform(p:vec3f, item:Placement) -> vec3f {
    return item.origin+rotate(p*item.size,item.angle);
}

struct ShadowSample {
    @builtin(position) pixel:vec4f,
    @location(0) uv:vec2f,
    @location(1) @interpolate(flat) kind:u32,
}

@vertex
fn sun_projection(@location(0) p:vec3f, @location(2) uv:vec2f, @location(4) kind:u32, item:Placement) -> ShadowSample {
    let pos=transform(p,item);
    let pixel=vec4f(to_clip(sun_uv(pos)), max(0.,(pos.z+32.)/scene.sun.w), 1.);
    return ShadowSample(pixel,uv,kind);
}

@fragment
fn altitude(v:ShadowSample) -> @location(0) vec4f {
    if v.kind==spark {discard;}
    if v.kind>=cutout {
        let texel=vec2i(v.uv*vec2f(textureDimensions(artwork)));
        if textureLoad(artwork,texel,0,0).a<0.5 {
            discard;
        }
    }
    let ground=smoothstep(2.,7.5,v.pixel.z*scene.sun.w-32.-1.25);
    return vec4f(v.pixel.z,ground,0.,1.);
}

@vertex
fn backdrop(@builtin(vertex_index) n:u32) -> @builtin(position) vec4f {
    let p = vec2f(f32((n<<1u)&2u), f32(n&2u));
    return vec4f(to_clip(p),1.,1.);
}

@fragment
fn clear_tile() -> @location(0) vec4f {
    return vec4f(0.);
}

fn grain(p:vec2f) -> f32 {
    return fract(52.982 * fract(dot(p,vec2f(0.06711056,0.00583715))));
}

fn noise(p:vec2f) -> f32 {
    let c = floor(p);
    let f = smoothstep(vec2f(0.),vec2f(1.),fract(p));
    let first = mix(grain(c),grain(c+vec2f(1.,0.)),f.x);
    let second = mix(grain(c+vec2f(0.,1.)),grain(c+vec2f(1.,1.)),f.x);
    return mix(first,second,f.y);
}

@fragment
fn sky(@builtin(position) pixel:vec4f) -> @location(0) vec4f {
    let uv = logical(pixel.xy)/midpoint - 1.;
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
    )*scene.sun.w;
    let bias=max(2.,scene.sun.w/510.+0.5);
    let occlusion = smoothstep(vec4f(bias),vec4f(bias+5.5),heights-(p.z+32.));
    let fraction = fract(at);
    let row = mix(occlusion.xz,occlusion.yw,fraction.x);
    return 1.-mix(row.x,row.y,fraction.y);
}

fn ground_light(p:vec3f) -> f32 {
    let uv=sun_uv(p);
    let texel=0.79/vec2f(textureDimensions(sunlight));
    let center=textureSampleLevel(sunlight,fabric,uv,0.).rg;
    let a=textureSampleLevel(sunlight,fabric,uv-texel,0.).rg;
    let b=textureSampleLevel(sunlight,fabric,uv+vec2f(texel.x,-texel.y),0.).rg;
    let c=textureSampleLevel(sunlight,fabric,uv+vec2f(-texel.x,texel.y),0.).rg;
    let d=textureSampleLevel(sunlight,fabric,uv+texel,0.).rg;
    let height=scene.sun.w*max(center.x,max(max(a.x,b.x),max(c.x,d.x)))-32.;
    let penumbra=0.82*smoothstep(8.,40.,height);
    return 1.-mix(center.y,0.25*(a.y+b.y+c.y+d.y),penumbra);
}

const tumble=6u;
const scattering=4096u;

struct Sprite {
    @builtin(position) pixel:vec4f,
    @location(0) pos:vec3f,
    @location(1) uv:vec2f,
    @location(2) disc:vec2f,
    @location(3) @interpolate(flat) tint:vec4f,
    @location(4) @interpolate(flat) kind:u32,
    @location(5) @interpolate(flat) flip:vec2f,
    @location(6) @interpolate(flat) mip:f32,
    @location(7) @interpolate(flat) source:vec4f,
    @location(8) sunlight:f32,
}

fn footprint(disc:vec2f, rotation:vec4f, shape:vec4f, direction:vec2f) -> vec2f {
    let inverse=vec4f(-rotation.xyz,rotation.w);
    let x=spin(vec3f(1.,0.,direction.x),inverse)*shape.xyz;
    let y=spin(vec3f(0.,1.,direction.y),inverse)*shape.xyz;
    let blur=shape.w*shape.w;
    let width=sqrt(dot(x,x)+blur);
    let skew=dot(x,y)/width;
    let height=sqrt(max(blur,dot(y,y)+blur-skew*skew));
    return vec2f(width*disc.x,skew*disc.x+height*disc.y);
}

@vertex
fn billboard(@builtin(vertex_index) n:u32, @location(0) area:vec4f,
             @location(1) source:vec4f, @location(2) feet:vec3f,
             @location(3) color:vec4f, @location(4) kind:u32,
             @location(5) slope:vec2f) -> Sprite {
    let c = vec2f(f32(n&1u),f32(n>>1u));
    let disc = c*2.-1.;
    var p = feet;
    var flip=sign(area.zw);
    var scatter = 0.;
    if kind==2u || kind==5u {
        let reach = disc*area.xy;
        let right = scene.right.xy;
        var plane = right*reach.x+vec2f(-right.y,right.x)*reach.y;
        let cast_axis = -scene.sun.xy/scene.sun.z;
        if source.w>0. {
            plane=footprint(disc,area,source,select(vec2f(0.),cast_axis,kind==5u));
        } else if kind==5u {
            let axis = select(vec2f(1.,0.),normalize(cast_axis),dot(cast_axis,cast_axis)>0.);
            let radius = area.y * 0.87 + area.z;
            let height = area.y * (0.86 + disc.x * 0.76);
            plane = cast_axis * height + (axis*disc.x+vec2f(-axis.y,axis.x)*disc.y)*radius;
        }
        if kind==5u {
            plane -= cast_axis * dot(plane,slope)/max(0.5,1.+dot(cast_axis,slope));
        }
        p = feet + vec3f(plane, 1.15+dot(plane,slope));
    } else if kind==3u {
        let reach = disc*area.xy;
        p = feet + scene.right.xyz*reach.x + scene.down.xyz*reach.y + scene.eye.xyz*12.;
    } else if kind==4u {
        let line = project(area.xyz)-project(feet);
        let span=length(line);
        let tangent=select(vec2f(1.,0.),line/max(0.001,span),span>0.001);
        let left = vec2f(-tangent.y,tangent.x);
        let width = max(area.w,1.5/scene.center.w);
        let side = (scene.right.xyz*left.x+scene.down.xyz*left.y)*(disc.y*width*0.5);
        p = mix(feet,area.xyz,c.x) + side;
        if u32(slope.y)==spark_stroke {
            p+=(scene.right.xyz*tangent.x+scene.down.xyz*tangent.y)*(disc.x*width*0.5);
            flip.x=span/(scene.center.w*width);
        }
    } else if kind==tumble {
        let reach=area.zw*disc*0.5/scene.center.w;
        let r=vec2f(slope.y,slope.x)*reach.x+vec2f(-slope.x,slope.y)*reach.y;
        p=feet+scene.right.xyz*r.x+scene.down.xyz*r.y;
    } else {
        let screen = area.xy + area.zw*c;
        let shift = (screen-project(feet))/scene.center.w;
        p = feet + scene.right.xyz*shift.x + scene.down.xyz*shift.y;
        if kind>tumble {
            p += scene.eye.xyz*slope.x;
            let shift_to_center = (area.zw*(0.5-c))/scene.center.w;
            let middle = p+scene.right.xyz*shift_to_center.x+scene.down.xyz*shift_to_center.y;
            scatter = mix(sunshine(middle),sunshine(mix(middle,p,0.75)),0.64);
        } else {
            let floor_normal=vec3f(-slope,1.);
            let height=dot(p-feet,floor_normal);
            let advance=(1.15-height)/max(dot(scene.eye.xyz,floor_normal),0.07);
            p += scene.eye.xyz * max(0.65,advance);
        }
    }
    let mip=max(0.,log2(max(1.,source.z/max(0.001,abs(area.z))))-0.58);
    var paint=color;
    if scene.lens.w>0. && suspended(feet) {
        let edge=distance(project(feet),scene.lens.xy)-scene.lens.z;
        paint.a*=mix(0.13,1.,smoothstep(-30.*scene.center.w,0.,edge));
    }
    return Sprite(clip(p),p,source.xy+source.zw*c,disc,paint,kind,flip,mip,vec4f(feet,slope.y),scatter);
}

const flare_stroke=1u;
const tracer_stroke=2u;
const droplet_stroke=3u;
const spark_stroke=4u;

struct Figure {
    @location(0) color:vec4f,
    @builtin(frag_depth) z:f32,
}

fn transport(n:vec3f,l:vec3f, thin:f32)->f32 {
    let direct=saturate(dot(n,l)*0.63+0.38);
    let through=saturate(-dot(l,scene.eye.xyz));
    let forward=through*through;
    return 0.13+0.88*direct+thin*(0.2+0.78*forward*forward);
}

fn smoke_color(v:Sprite,p:vec3f,field:vec3f)->vec3f {
    let slope=field.xy*2.-1.;
    let z=sqrt(saturate(1.-dot(slope,slope)));
    let normal=scene.right.xyz*slope.x+scene.down.xyz*slope.y+scene.eye.xyz*z;
    let thin=1.-field.z;
    let pigment=v.tint.rgb*(0.69+field.z*0.35);
    let sky=scene.ambient.rgb*(0.71+normal.z*0.16)+scene.haze.rgb*0.18;
    let fill=mix(sky,vec3f(dot(sky,vec3f(0.3,0.58,0.12))),0.56);
    let sun=scene.daylight.rgb*v.sunlight*transport(normal,scene.sun.xyz,thin);
    var radiance=pigment*(fill+sun);
    let cell=vec2u(logical(v.pixel.xy)/vec2f(80.,75.));
    let tile=(cell.x+cell.y*10u)*2u;
    for (var i=0u;i<8u;i++) {
        let handle=scene.tiles[tile+i/4u][i%4u];
        if handle==0u {break;}
        let index=handle-1u;
        let light=scene.lights[index];
        let ray=light.origin.xyz-p;
        let radius=light.origin.w;
        let d2=max(0.001,dot(ray,ray));
        if d2>=radius*radius { continue; }
        let d=sqrt(d2);
        let attenuation=1.-d/radius;
        let incident=light.color.rgb*light.color.w*attenuation*attenuation;
        let glow=transport(normal,ray/d,thin);
        let scatter=mix(pigment,vec3f(1.),0.22)*glow;
        radiance+=incident*scatter*visible(index,-ray,d,radius);
    }
    let bright=max(vec3f(0.),radiance-0.72);
    return min(radiance,vec3f(0.72))+bright/(1.+bright*3.1);
}

@fragment
fn figure(v:Sprite) -> Figure {
    let falloff=1.-dot(v.disc,v.disc);
    if v.kind==2u {
        let a = saturate(falloff);
        return Figure(vec4f(v.tint.rgb,v.tint.a*a*a),v.pixel.z);
    }
    if v.kind==5u {
        let shade=sunshine(v.pos)*smoothstep(0.,0.59,falloff);
        return Figure(vec4f(v.tint.rgb,v.tint.a*shade),v.pixel.z);
    }
    if v.kind==3u {
        let a = max(0.,1.-length(v.disc));
        return Figure(vec4f(v.tint.rgb,v.tint.a*a*a*a),v.pixel.z);
    }
    if v.kind==4u {
        let style=u32(v.source.w);
        let along=saturate(v.disc.x*0.5+0.5);
        let across=abs(v.disc.y);
        if style==tracer_stroke {
            let tip=1.-smoothstep(0.88,1.,along);
            let radius=0.16+0.75*along*tip;
            let heat=1.-smoothstep(0.08,radius,across);
            let film=smoothstep(0.,0.76,along)*(1.-smoothstep(0.95,1.,along));
            let light=mix(v.tint.rgb,vec3f(1.,1.,0.91),heat*along);
            return Figure(vec4f(light,v.tint.a*film*heat),v.pixel.z);
        }
        if style==spark_stroke {
            let span=v.flip.x;
            let offset=(1.-along)*(span+1.)-0.5;
            let distance=length(vec2f(offset,0.5*across));
            let hot=1.-smoothstep(0.055,0.21,distance);
            let skirt=1.-smoothstep(0.04,0.50,distance);
            let tail=saturate(1.-offset/max(0.01,span));
            let taper=tail*(1.-smoothstep(0.02,0.08+0.29*tail,across))*smoothstep(-0.02,0.12,offset);
            let rgb=mix(v.tint.rgb,vec3f(1.,1.,0.93),0.94*hot+0.32*taper);
            let coverage=0.46*skirt*skirt+2.55*hot+1.24*taper;
            return Figure(vec4f(rgb,saturate(v.tint.a*coverage)),v.pixel.z);
        }
        if style==droplet_stroke {
            let bulb=smoothstep(0.,0.74,along)*(1.-smoothstep(0.76,1.,along));
            let radius=0.12+0.85*sqrt(bulb);
            let dye=1.-smoothstep(radius*0.53,radius,across);
            let shine=max(0.,1.-length(vec2f(along-0.73,v.disc.y+0.24)*vec2f(8.,3.)));
            let rgb=v.tint.rgb*(0.62+0.38*dye)+vec3f(0.32,0.11,0.08)*shine*shine;
            return Figure(vec4f(rgb,v.tint.a*dye*smoothstep(0.,0.27,along)),v.pixel.z);
        }
        if style==flare_stroke {
            let pressure=pow(1.-along,1.35);
            let skirt=pressure*(0.6+0.35*sin(5.2*along));
            let flare=1.-smoothstep(skirt*0.48,skirt+0.055,across);
            let core=1.-smoothstep(0.08,0.65,along*0.54+across*1.52);
            let rgb=mix(v.tint.rgb,vec3f(1.,1.,0.92),core);
            let a=(1.-smoothstep(0.55,1.,along))*flare;
            return Figure(vec4f(rgb,v.tint.a*a),v.pixel.z);
        }
        let edge=1.-smoothstep(0.32,1.,abs(v.disc.y));
        return Figure(vec4f(v.tint.rgb,v.tint.a*edge),v.pixel.z);
    }
    let texel = vec2i(floor(v.uv));
    let uv=v.uv/vec2f(textureDimensions(base_sheet));
    var dye=vec4f(0.);
    let cloud=(v.kind&scattering)!=0u;
    if v.kind==1u || v.kind==tumble || cloud {
        dye=textureSampleLevel(base_sheet,portrait,uv,v.mip);
    } else {
        dye=textureLoad(base_sheet,texel,0);
    }
    var diffuse = dye*v.tint;
    if diffuse.a<=0. {
        discard;
    }
    var n = scene.eye.xyz;
    var p = v.pos;
    var gloss = 0.1;
    if v.kind>tumble {
        p+=scene.eye.xyz*max(0.,(v.source.z+0.65-p.z)/max(0.07,scene.eye.z));
        let ray=p-v.source.xyz;
        let open=visible(v.kind&~scattering,ray,length(ray),v.source.w);
        diffuse.a*=smoothstep(0.35,0.82,open);
        if diffuse.a<=0. {
            discard;
        }
        if cloud {
            let color=smoke_color(v,p,dye.rgb);
            return Figure(vec4f(color,diffuse.a),depth(p));
        }
    }
    if v.kind==1u {
        let relief_texel = textureSampleLevel(normal_sheet,portrait,uv,v.mip);
        let relief_normal = relief_texel.rgb*2./max(0.001,relief_texel.a)-1.;
        let attributes = textureSampleLevel(depth_sheet,portrait,uv,v.mip);
        let channels = attributes.rgb/max(0.001,attributes.a);
        diffuse = vec4f(dye.rgb/dye.a*mix(vec3f(1.),v.tint.rgb,channels.g),diffuse.a);
        gloss = 0.08+0.6*channels.b;
        n = normalize(scene.right.xyz*(relief_normal.x*v.flip.x)
                      -scene.down.xyz*(relief_normal.y*v.flip.y)
                      +scene.eye.xyz*relief_normal.z);
        p += scene.eye.xyz*channels.r*12.;
    }
    var sunlight_amount=v.sunlight;
    if v.kind<=tumble {
        sunlight_amount=sunshine(p+n*1.25);
    }
    let lit=illuminate(p,n,v.pixel.xy,diffuse.rgb,gloss,sunlight_amount);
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

fn illuminate(p:vec3f, n:vec3f, pixel:vec2f, pigment:vec3f, gloss:f32, exposure:f32) -> vec3f {
    let side = max(0.,dot(n,scene.sun.xyz));
    let sun = scene.daylight.rgb*exposure;
    let ambient = scene.ambient.rgb * (0.78+0.22*n.z);
    var diffuse = ambient + sun*side;
    var shine = sun * specular(n,scene.sun.xyz);
    let slot = vec2u(logical(pixel)/vec2f(80.,75.));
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

fn foliage(p:vec3f, weight:f32) -> vec3f {
    let wind=scene.motion.x;
    let phase=dot(p.xy,vec2f(0.0092,-0.0061));
    let gust=sin(phase-wind*4.)+0.38*sin(phase*1.7-wind*9.);
    let flutter=sin(phase*3.+wind*14.);
    let sway=(0.8*gust+0.17*flutter)*weight;
    return p+vec3f(4.4*sway,1.9*sway,0.82*weight*flutter);
}

fn billow(pos:vec3f, normal:vec3f, uv:vec2f, color:vec4f) -> Surface {
    let wind=scene.motion.x;
    let axis=vec3f(0.82,0.57,0.13);
    let wave=vec3f(0.047,-0.032,0.064);
    let phase=dot(wave,pos)-wind*9.;
    let ripple=2.3*dot(wave,pos)+wind*15.;
    let gust=0.93+0.36*sin(4.*wind+dot(pos.xy,vec2f(0.0092,-0.0061)));
    let weight=color.a*color.a*gust;
    let sweep=weight*(2.1+3.1*sin(phase)+0.79*sin(ripple));
    let hem=pos+axis*sweep;
    let slope=wave*(weight*(3.1*cos(phase)+1.817*cos(ripple)));
    let drape=normalize(normal-slope*dot(axis,normal)/(1.+dot(axis,slope)));
    return Surface(clip(hem),hem,drape,uv,vec4f(color.rgb,1.),breeze);
}

@vertex
fn mesh(@location(0) p:vec3f,@location(1) n:vec3f,@location(2) uv:vec2f,
        @location(3) color:vec4f,@location(4) kind:u32,item:Placement) -> Surface {
    var pos=transform(p,item);
    if (kind & 255u)==wind_cutout {pos=foliage(pos,color.a);}
    let normal=normalize(rotate(n/item.size,item.angle));
    if kind==breeze {return billow(pos,normal,uv,color);}
    let paint=select(color.rgb*item.tint.rgb,color.rgb,color.a>0.);
    let slot=u32(round(item.tint.a*255.));
    if kind==spark {
        let phase=scene.motion.x;
        let seed=dot(pos,vec3f(0.096,0.038,-0.047));
        let lift=sin(21.*phase+seed);
        pos+=vec3f(sin(14.*phase+seed)*2.1,cos(19.*phase+seed)*1.3,lift*4.);
        let glow=paint*vec3f(1.,0.78+0.22*lift,0.7+0.3*lift);
        var pixel=clip(pos);
        if slot<64u && scene.lights[slot].color.w<=0. {
            pixel=vec4f(2.,2.,2.,1.);
        }
        return Surface(pixel,pos,normal,uv,vec4f(glow,1.),window);
    }
    let surface_kind=select(kind,lantern+slot,kind==window && slot<64u);
    return Surface(clip(pos),pos,normal,uv,vec4f(paint,color.a),surface_kind);
}

const canvas = 4u;
const mushroom_cap = 11u;
const mushroom_stem = 14u;
const flagstones = 15u;
const shingles = 20u;
const canal = 21u;
const woodland = 22u;
const window = 23u;
const lantern = 24u;
const spark = 88u;
const breeze = 89u;
const painted_ground = 128u;
const foreground_flag = 256u;
const roof_flag = 512u;
const cutout = 129u;
const wind_cutout = 130u;
const heat_cutout = 131u;
const water_cutout = 132u;

fn danger(p:vec2f, lit:vec3f) -> vec3f {
    if scene.zone.z<0. {
        return lit;
    }
    let pixel = scene.next_zone.w;
    let width = max(1.9,1.35*pixel);
    let edge = length(p-scene.zone.xy) - scene.zone.z;
    let glow = max(16.,width*4.);
    if edge>glow || scene.zone.z==0. {
        return lit*vec3f(0.86,0.61,0.69)+vec3f(0.23,0.018,0.032);
    }
    var color=lit;
    if scene.next_zone.z>0. {
        let delta=p-scene.next_zone.xy;
        let gap=abs(length(delta)-scene.next_zone.z);
        if gap<width*2. && dot(delta,delta)>0. {
            let circumference = 6.2831853 * scene.next_zone.z;
            let dashes=max(4.,round(circumference / max(43.,20.*pixel)));
            let turn=atan2(delta.y,delta.x) / 6.2831853;
            let dash=1.-smoothstep(0.19,0.29,abs(fract(turn*dashes)-0.5));
            let ink=1.-smoothstep(0.18,0.73,gap/width);
            color=mix(lit,vec3f(0.06,0.12,0.19),dash*0.52*(1.-smoothstep(0.69,1.4,gap/width)));
            color=mix(color,vec3f(1.),ink*0.86*dash);
        }
    }
    if edge < -glow {
        return color;
    }
    let hazard=color*vec3f(0.86,0.61,0.69)+vec3f(0.23,0.018,0.032);
    color=mix(color,hazard,smoothstep(-width,width,edge));
    let ember=1.-smoothstep(0.,glow,abs(edge));
    color=mix(color,vec3f(1.,0.22,0.04),ember*(0.39+0.18*scene.zone.w));
    let core=1.-smoothstep(0.56,1.31,abs(edge)/width);
    return mix(color,vec3f(1.,0.79,0.38)+scene.zone.w*vec3f(0.,0.09,0.21),core);
}

fn surroundings(v:Surface, distance:f32)->vec3f {
    let p=v.pos.xy;
    let bank=1.-smoothstep(19.,69.,distance);
    let swirl=noise(p/128.);
    let shadows=mix(sunshine(v.pos),1.,smoothstep(160.,245.,distance));
    var color=v.tint.rgb;
    if v.kind==canal {
        let axis=p*vec2f(0.019,0.12)+swirl*2.;
        let ripple=noise(axis)+noise(axis*vec2f(2.4,1.55))*0.47;
        color*=0.69+0.29*swirl+0.24*ripple;
        color+=smoothstep(1.046,1.29,ripple)*vec3f(0.25,0.22,0.18);
        color*=1.-bank*0.39;
    } else {
        let canopy=noise(p/26.+swirl);
        let mip=max(0.,log2(1.55/scene.center.w));
        let moss=textureSampleLevel(materials,fabric,p/170.+swirl*0.21,5,mip).rgb;
        color=mix(color,moss,0.62)*(0.44+swirl*0.39+canopy*0.38);
        color+=vec3f(0.084,0.064,0.028)*smoothstep(0.68,0.95,canopy);
    }
    color*=0.56+0.44*shadows;
    return mix(color,scene.sky.rgb*0.61,0.67*smoothstep(230.,1520.,distance));
}

struct Material {
    base:vec3f,
    detail:vec3f,
}

fn cloth(v:Surface, dx:vec2f, dy:vec2f) -> Material {
    let span = max(dot(dx,dx),dot(dy,dy));
    let mip = 0.5 * log2(max(1.e-10,span)) + log2(f32(textureDimensions(materials).x));
    var base = v.tint.rgb;
    let weave=select(v.kind,canvas,v.kind==breeze);
    let tile = i32(weave)-select(0,1,weave>=flagstones);
    let soil = v.kind==5u || v.kind==8u;
    var uv = v.uv;
    let patchwork = noise(v.pos.xy/287.);
    if soil {
        let sway=vec2f(noise(v.pos.xy/138.),noise(v.pos.yx/151.+14.));
        uv += sway*0.22;
    }
    base *= textureSampleLevel(materials,fabric,uv,tile,mip).rgb;
    let detail = textureSampleLevel(relief,fabric,uv,tile,mip).rgb*2.-1.;
    if soil {
        let twist = mat2x2f(vec2f(0.41,0.73),vec2f(-0.73,0.41));
        let other = textureSampleLevel(materials,fabric,twist*v.uv,tile,mip+log2(length(twist[0])));
        base = mix(base,other.rgb,0.11+0.63*patchwork);
        if v.kind==5u {
            let clearing = smoothstep(0.08,0.58,noise(v.pos.xy/382.+17.));
            base *= mix(vec3f(0.95,0.76,1.15),vec3f(0.77,0.88,0.81),clearing);
            base += vec3f(0.076,0.024,0.008)*(1.-clearing);
        } else {
            base *= mix(vec3f(0.78,0.63,0.65),vec3f(1.02,1.02,1.),patchwork);
        }
    } else {
        let wear=grain(floor(v.uv*4.));
        base *= (0.85+patchwork*0.15);
        if v.kind==2u {
            let stain = smoothstep(0.45,0.8,noise(v.pos.xy/83.));
            base *= mix(vec3f(1.,1.,1.),vec3f(0.79,0.73,0.66),stain)*(0.91+0.12*wear);
        }
    }
    return Material(base,detail);
}

fn illustration(v:Surface, dx:vec2f, dy:vec2f, px:vec3f, py:vec3f) -> vec4f {
    let inset=0.5/vec2f(textureDimensions(artwork));
    var uv=clamp(v.uv,inset,vec2f(1.)-inset);
    if v.kind==heat_cutout {
        let flame=dot(v.pos.xy,vec2f(0.095,-0.146));
        let phase=scene.motion.x;
        uv+=inset*vec2f(sin(flame+phase*32.),cos(flame*1.7-phase*18.))*1.18;
    }
    let paint=textureSampleGrad(artwork,fabric,uv,0,dx,dy);
    if v.kind>=cutout && paint.a<0.5 {
        discard;
    }
    let relief_sample=textureSampleGrad(artwork,fabric,uv,1,dx,dy);
    let detail=(relief_sample.rgb-vec3f(128./255.))*2.;
    let tangent=px*dy.y-py*dx.y;
    let down=py*dx.x-px*dy.x;
    let basis=sign(dx.x*dy.y-dx.y*dy.x)*inverseSqrt(max(1.e-14,max(dot(tangent,tangent),dot(down,down))));
    let perturb=(detail.x*tangent+detail.y*down)*basis;
    let n=normalize(v.normal+perturb*0.52);
    let relief_shade=1.-0.105*detail.z;
    let tint=paint.rgb*v.tint.rgb/max(0.01,paint.a);
    let incident=scene.ambient.rgb*(0.78+0.22*v.normal.z)+scene.daylight.rgb*max(0.,dot(v.normal,scene.sun.xyz));
    let pigment=tint*relief_shade/mix(vec3f(1.),incident,0.84);
    let receiver=v.pos+1.25*n;
    let bank=v.kind==cutout && v.tint.a<0.999 && v.pos.z<8.;
    var shade=0.;
    if v.kind==painted_ground {
        shade=ground_light(receiver);
    } else if bank {
        shade=mix(ground_light(receiver),sunshine(receiver),smoothstep(0.,8.,v.pos.z));
    } else {
        shade=sunshine(receiver);
    }
    let exposure=0.14+0.86*shade;
    var rgb=illuminate(v.pos,n,v.pixel.xy,pigment,0.095,exposure);
    if (v.kind & 255u)==wind_cutout {
        let flicker=sin(dot(v.pos,vec3f(0.054,0.032,0.067))-scene.motion.x*7.);
        rgb*=1.+v.tint.a*0.058*flicker;
    } else if v.kind==heat_cutout {
        let glow=smoothstep(0.28,0.84,tint.r-tint.b*0.48);
        let ripple=0.5+0.5*sin(0.16*v.pos.y+noise(v.pos.xy/15.)*6.+scene.motion.x*9.);
        let ember=vec3f(1.,tint.g*0.79+0.13+0.24*ripple,tint.b+0.095*ripple);
        rgb=mix(rgb,ember,0.78*glow);
    } else if v.kind==water_cutout {
        let phase=dot(v.pos.xy,vec2f(0.061,-0.151))-scene.motion.x*9.;
        let shimmer=smoothstep(0.66,1.,sin(phase+noise(v.pos.xy/17.)*4.));
        rgb+=vec3f(0.14,0.19,0.22)*shimmer;
    }
    let lit=shaded(v.pos,rgb);
    if bank {
        return mix(stream(v.pos.xy,lit),lit,smoothstep(0.,8.,v.pos.z));
    }
    return lit;
}

fn stream(point:vec2f, lit:vec4f) -> vec4f {
    if scene.motion.z==0. {return lit;}
    let edge=vec2f(0.5)/vec2f(textureDimensions(currents));
    let uv=clamp(point*scene.bounds.xy,edge,vec2f(1.)-edge);
    let sample=textureSampleLevel(currents,fabric,uv,0.);
    let depth=smoothstep(0.07,0.61,sample.b);
    if depth==0. {return lit;}
    let path=sample.rg*2.-1.;
    let side=sample.a*2.-1.;
    let eddy=noise(point/18.)+0.38*noise(point.yx/7.);
    let cycle=scene.motion.x;
    let phase=5.*cycle-eddy*1.6-side*side*1.7;
    let wave=dot(path,vec2f(cos(phase),-sin(phase)));
    let twice=vec2f(2.*path.x*path.y,path.y*path.y-path.x*path.x);
    let spin=8.*cycle-eddy*4.3+2.6*side;
    let crest=dot(twice,vec2f(cos(spin),-sin(spin)));
    let glint=smoothstep(0.54,0.96,crest*0.68+wave*0.32);
    let bounce=lit.rgb*(wave*0.085-crest*0.052);
    let gleam=vec3f(0.63,0.85,1.)*glint*(0.14+0.29*eddy);
    return vec4f(lit.rgb+(bounce+gleam)*depth,lit.a);
}

@fragment
fn ground(v:Surface) -> @location(0) vec4f {
    let dx=dpdx(v.uv);
    let dy=dpdy(v.uv);
    let px=dpdx(v.pos);
    let py=dpdy(v.pos);
    if v.kind==painted_ground {
        return stream(v.pos.xy,illustration(v,dx,dy,px,py));
    }
    let material = cloth(v,dx,dy);
    let n=normalize(material.detail*vec3f(0.82,-0.82,1.));
    let gloss=select(0.065,0.32,v.kind==2u || v.kind==3u || v.kind==7u);
    let rgb = illuminate(v.pos,n,v.pixel.xy,material.base,gloss,ground_light(v.pos+n*1.25));
    return stream(v.pos.xy,shaded(v.pos,rgb));
}

fn shaded(p:vec3f, rgb:vec3f) -> vec4f {
    let uv=clamp(p.xy*scene.bounds.xy,vec2f(0.001),vec2f(0.999));
    let occlusion=textureSampleLevel(contacts,fabric,uv,0.);
    let ground=occlusion.r*(1.-smoothstep(0.,18.,p.z));
    let contact_z=dot(occlusion.ba,vec2f(255.,65280.));
    let deck=occlusion.g*(1.-smoothstep(0.,6.,abs(contact_z-p.z)));
    let contact=max(ground,deck);
    return vec4f(danger(p.xy,rgb*(1.-contact*0.49)),1.);
}

fn foreground(v:Surface)->bool {
    return scene.motion.w>0. && v.kind>=foreground_flag && v.pos.z>33.;
}

fn opacity(v:Surface)->f32 {
    let slot=vec2u(logical(v.pixel.xy)/vec2f(80.,75.));
    let tile=(slot.x+slot.y*10u)*2u;
    let interest=mix(midpoint,project(scene.focus.xyz),select(0.,0.22,scene.focus.w>0.));
    let field=(logical(v.pixel.xy)-interest)/vec2f(425.,302.);
    let gust=noise(v.pos.xy/107.);
    let d=length(field)+0.085*(gust-0.5);
    let rim=smoothstep(0.42,1.22,d);
    let low=smoothstep(38.,126.,v.pos.z);
    let tint=0.075+0.74*rim*rim;
    var alpha=select(mix(0.68,tint,low),1.,(v.kind & roof_flag)!=0u);
    for (var j=0u;j<8u;j++) {
        let handle=scene.coverage[tile+j/4u][j%4u];
        if handle==0u {
            break;
        }
        let opening=scene.clearings[handle-1u];
        if v.pos.z<opening.z+34. {
            continue;
        }
        let shift=(logical(v.pixel.xy)-opening.xy)/opening.w;
        let edge=length(shift)+0.09*(gust-0.5);
        alpha=min(alpha,mix(0.015,1.,smoothstep(0.12,1.,edge)));
    }
    return alpha;
}

@fragment
fn canopy(v:Surface)->@location(0) vec4f {
    let dx=dpdx(v.uv);
    let dy=dpdy(v.uv);
    let px=dpdx(v.pos);
    let py=dpdy(v.pos);
    if !foreground(v) {discard;}
    let c=illustration(v,dx,dy,px,py);
    return vec4f(c.rgb,opacity(v));
}

@fragment
fn surface(v:Surface) -> @location(0) vec4f {
    return paint_surface(v,false);
}

fn scope_mask(v:Surface)->f32 {
    if scene.exposure.w<=0. {return 1.;}
    let cover=v.pos-scene.exposure.xyz;
    if cover.z<=2. || dot(cover,scene.eye.xyz)<=4. {return 1.;}
    let edge=distance(logical(v.pixel.xy),project(scene.exposure.xyz));
    return smoothstep(0.54*scene.exposure.w,scene.exposure.w,edge);
}

@fragment
fn bridge(v:Surface) -> Figure {
    let c=paint_surface(v,true);
    let edge=distance(logical(v.pixel.xy),scene.lens.xy)-scene.lens.z;
    let feather=max(1.,min(scene.lens.z*0.33,46.*scene.center.w));
    let mask=smoothstep(-feather,0.,edge);
    let alpha=min(mix(0.115,1.,mask),mix(0.046,1.,scope_mask(v)));
    let base=select(scene.focus.z,scene.exposure.z,scope_mask(v)<1.);
    let height=max(0.,v.pos.z-base);
    let lift=min(2.,0.15+height/128.);
    let compressed=v.pos-scene.eye.xyz*((height-lift)/max(0.001,scene.eye.z));
    return Figure(vec4f(c.rgb,c.a*alpha),depth(compressed));
}

fn paint_surface(v:Surface, overlay:bool) -> vec4f {
    let dx = dpdx(v.uv);
    let dy = dpdy(v.uv);
    let px = dpdx(v.pos);
    let py = dpdy(v.pos);
    if foreground(v) {discard;}
    let outside=max(-v.pos.xy,v.pos.xy-scene.bounds.zw);
    let shore=max(outside.x,outside.y);
    if v.kind==canal || v.kind==woodland {
        if overlay {discard;}
        return vec4f(surroundings(v,shore),1.);
    }
    let sight = v.pos-scene.focus.xyz;
    let focus = logical(v.pixel.xy)-project(scene.focus.xyz)+vec2f(0.,scene.center.w*14.);
    let support=v.normal.z>0.85 && dot(sight,v.normal)<2.5;
    let in_passage=scene.lens.w>0. && distance(logical(v.pixel.xy),scene.lens.xy)<scene.lens.z && suspended(v.pos);
    if overlay!=(in_passage || scope_mask(v)<1.) {discard;}
    let opening=mix(min(scene.focus.w,14.*scene.center.w),scene.focus.w,smoothstep(55.,136.,sight.z));
    if !overlay && !support && sight.z>2. && dot(sight,scene.eye.xyz)>4. &&
       dot(focus,focus)<opening*opening {
        let border = dot(focus,focus)/(opening*opening);
        if smoothstep(0.93,1.,border)<grain(v.pixel.xy) {
            discard;
        }
    }
    if v.kind>=cutout {
        return illustration(v,dx,dy,px,py);
    }
    var n = normalize(v.normal);
    var base = v.tint.rgb;
    var gloss = 0.065;
    if v.kind<10u || (v.kind>=flagstones && v.kind<=shingles) || v.kind==breeze {
        let material = cloth(v,dx,dy);
        let detail = material.detail;
        base = material.base;
        if v.kind==flagstones && v.pos.z<14. {
            let fringe = noise(v.pos.xy/22.)*8.+noise(v.pos.yx/5.)*6.;
            let grass = textureSampleGrad(materials,fabric,v.pos.xy/194.,5,px.xy/194.,py.xy/194.).rgb;
            base=mix(grass,base,smoothstep(fringe-6.,fringe,v.pos.z));
        }
        let axis = select(up,vec3f(0.,-sign(n.z),0.),abs(n.z)>0.75);
        let tangent = normalize(cross(n,axis));
        let bitangent = cross(tangent,n);
        n = normalize(n*detail.z + (detail.x*tangent+detail.y*bitangent)*0.82);
        if v.kind==breeze {
            let spun=mix(v.tint.rgb,base,0.42);
            let exposure=sunshine(v.pos+scene.sun.xyz*9.);
            let wrap=0.26+0.83*max(0.,dot(-n,scene.sun.xyz));
            let transmitted=spun*(scene.ambient.rgb*0.15+scene.daylight.rgb*exposure*wrap);
            let reflected=illuminate(v.pos,n,v.pixel.xy,spun,gloss,exposure);
            return shaded(v.pos,reflected+transmitted);
        }
        if v.kind==2u || v.kind==3u || v.kind==7u {
            gloss=0.32;
        }
    } else if v.kind>=mushroom_cap && v.kind<=mushroom_stem {
        let tile = i32(v.kind-1u);
        base *= textureSampleGrad(materials,fabric,v.uv,tile,dx,dy).rgb;
        let detail = textureSampleGrad(relief,fabric,v.uv,tile,dx,dy).rgb*2.-1.;
        let u = px*dy.y-py*dx.y;
        let vdir = py*dx.x-px*dy.x;
        let basis = sign(dx.x*dy.y-dx.y*dy.x)*inverseSqrt(max(1e-14,max(dot(u,u),dot(vdir,vdir))));
        n = normalize(n*detail.z+(u*detail.x-vdir*detail.y)*basis);
        gloss=select(0.66,0.09,v.kind==mushroom_stem);
    } else if v.kind==window {
        return vec4f(danger(v.pos.xy,base),1.);
    } else if v.kind>=lantern {
        let light = scene.lights[v.kind-lantern];
        if light.color.w>0. {
            return vec4f(mix(light.color.rgb,vec3f(1.),0.55),1.);
        }
        base=vec3f(0.18,0.145,0.12);
        gloss=0.05;
    }
    let rgb = illuminate(v.pos,n,v.pixel.xy,base,gloss,sunshine(v.pos+n*1.25));
    if shore>0. {
        return vec4f(mix(rgb,scene.sky.rgb*0.57,smoothstep(18.,595.,shore)*0.82),1.);
    }
    return shaded(v.pos,rgb);
}

fn visible(index:u32, ray:vec3f, distance:f32, radius:f32) -> f32 {
    let moving=index>=64u;
    let side=select(48,24,moving);
    let width=i32(textureDimensions(lamplight).x);
    let columns=width/side;
    let cell=i32(index)-select(0,64,moving);
    let start=vec2i(cell%columns,cell/columns)*side+vec2i(0,select(0,width,moving));
    let folded = ray/max(0.001,dot(abs(ray),vec3f(1.)));
    let quadrant = select(vec2f(-1.),vec2f(1.),folded.xy>=vec2f(0.));
    let oct = select(folded.xy,(1.-abs(folded.yx))*quadrant,ray.z>0.);
    let at = clamp((oct+1.)*(0.5*f32(side)) - 0.5, vec2f(0.), vec2f(f32(side-1)));
    let origin = min(vec2i(at),vec2i(side-2));
    let base = origin + start;
    let a=textureLoad(lamplight,base,0);
    let b=textureLoad(lamplight,base+vec2i(1,0),0);
    let c=textureLoad(lamplight,base+vec2i(0,1),0);
    let d=textureLoad(lamplight,base+vec2i(1,1),0);
    let blockers = vec4f(a.r,b.r,c.r,d.r)*radius;
    let edge = 2.+distance*0.03;
    var occlusion = smoothstep(vec4f(edge),vec4f(edge*2.),distance-blockers);
    let cover=vec4f(a.b,b.b,c.b,d.b);
    if any(cover>vec4f(0.)) {
        let path=distance-vec4f(a.g,b.g,c.g,d.g)*radius;
        let moving_shadow=smoothstep(vec4f(edge),vec4f(edge*3.),path)*cover;
        occlusion=max(occlusion,moving_shadow*0.9);
    }
    let fraction = at-vec2f(origin);
    let row = mix(occlusion.xz,occlusion.yw,fraction.x);
    return 1.-mix(row.x,row.y,fraction.y);
}
