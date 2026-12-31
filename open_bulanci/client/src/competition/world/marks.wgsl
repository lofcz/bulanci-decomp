@group(1) @binding(7) var arena_depth:texture_depth_2d;
@group(1) @binding(8) var depth_test:sampler_comparison;

struct Stamp {
    @builtin(position) pixel:vec4f,
    @location(0) pos:vec3f,
    @location(1) @interpolate(flat) normal:vec3f,
    @location(2) @interpolate(flat) tangent:vec3f,
    @location(3) @interpolate(flat) pigment:vec4f,
    @location(4) @interpolate(flat) bounds:vec4f,
    @location(5) @interpolate(flat) style:u32,
    @location(6) disc:vec2f,
    @location(7) @interpolate(flat) shadow:vec2f,
}

@vertex
fn stamp(@builtin(vertex_index) n:u32, @location(0) area:vec4f, @location(1) axis:vec4f,
         @location(2) center:vec3f, @location(3) tint:vec4f, @location(4) style:u32, @location(5) shadow:vec2f) -> Stamp {
    let c = vec2f(f32(n&1u),f32(n>>1u))*2.-1.;
    let normal=axis.xyz;
    let edge=select(up,vec3f(0.,-1.,0.),abs(normal.z)>0.88);
    let tangent=normalize(cross(normal,edge));
    let rotated=tangent*area.z+cross(normal,tangent)*area.w;
    let p=center+rotated*(area.x*c.x)+cross(normal,rotated)*(area.y*c.y);
    return Stamp(clip(p),p,normal,rotated,tint,vec4f(area.xy,axis.w,area.z*7.+area.w*11.),style,c,shadow);
}

const crater=0u;
const splinter=1u;
const dent=2u;
const fracture=3u;
const scorch=4u;
const blood=5u;
const scuff=6u;
const rip=7u;
const landing_mark=8u;
const leaves=9u;
const ceramic=10u;
const cloud_shadow=11u;

fn landing(xy:vec2f, d:f32, tint:vec4f, edge:f32) -> vec4f {
    let a=abs(xy);
    let major=max(a.x,a.y);
    let minor=min(a.x,a.y);
    let diagonal=0.707107*(major-minor);
    let width=max(0.026,edge);
    let outer=max(abs(d-0.877)-width,0.128-minor);
    let inner=max(abs(d-0.465)-width*0.72,0.152-diagonal);
    let ticks=max(abs(major-0.57)-0.165,minor-width*0.86);
    let dots=length(vec2f(major-0.878,minor))-width*1.52;
    let dist=min(min(outer,inner),min(ticks,dots));
    let ink=1.-smoothstep(-edge,edge,dist);
    let outline=1.-smoothstep(edge*0.36,edge*2.35,dist);
    let needle=d-max(width*1.64,0.06);
    let hit=1.-smoothstep(-edge,edge,needle);
    let opacity=max(max(outline*0.81,ink),hit);
    let pigment=mix(tint.rgb,mix(tint.rgb,vec3f(1.),0.56),hit);
    let color=mix(vec3f(0.027,0.025,0.043),pigment,max(ink,hit));
    return vec4f(color,tint.a*opacity);
}

@fragment
fn stain(v:Stamp) -> @location(0) vec4f {
    let p=v.pos;
    let xy=v.disc;
    let d=length(xy);
    let uv=v.pixel.xy/scene.raster.zw;
    let tolerance=v.bounds.z/(65536.*max(0.35,dot(v.normal,scene.eye.xyz)));
    let front=textureSampleCompareLevel(arena_depth,depth_test,uv,v.pixel.z-tolerance);
    let back=textureSampleCompareLevel(arena_depth,depth_test,uv,v.pixel.z+tolerance);
    if front-back<0.5 || d>1. {
        discard;
    }
    let seed=v.bounds.w;
    let edge=clamp(0.65/(scene.center.w*v.bounds.x),0.012,0.28);
    if v.style==landing_mark {return landing(xy,d,v.pigment,edge);}
    if v.style==cloud_shadow {
        if v.shadow.x==0. {discard;}
        let ray=v.bounds.x*(v.tangent*xy.x+cross(v.normal,v.tangent)*xy.y);
        let open=visible(u32(v.shadow.x),ray,length(ray),v.shadow.y);
        if open<0.92 {discard;}
        let shift=scene.sun.xy*0.33;
        let radial=length(ray.xy/v.bounds.x+shift);
        let cover=1.-smoothstep(0.35,0.93,radial+0.12*(noise(p.xy*0.04)-0.5));
        let skirt=1.-smoothstep(0.78,1.,d);
        let sun=sunshine(p+v.normal*1.25);
        return vec4f(v.pigment.rgb,v.pigment.a*cover*skirt*(0.25+sun*0.75));
    }
    let graininess=noise(xy*7.+seed);
    let r=d+0.29*(graininess-0.5);
    let dir=xy/max(0.001,d);
    let light=dot(v.tangent*dir.x+cross(v.normal,v.tangent)*dir.y,scene.sun.xyz);
    var pigment=v.pigment.rgb;
    var alpha=1.;
    var gloss=0.;
    if v.style==scorch {
        if v.shadow.x>0. {
            let ray=v.bounds.x*v.tangent*xy.x+v.bounds.y*cross(v.normal,v.tangent)*xy.y;
            if visible(u32(v.shadow.x),ray,length(ray),v.shadow.y)<0.98 { discard; }
        }
        let smoke=r+0.38*(noise(xy*3.1+seed)-0.5);
        let soot=1.-smoothstep(0.13,0.93,smoke);
        let speck=grain(floor(p.xy*1.35));
        alpha=soot*(0.78+0.22*speck);
        pigment=mix(vec3f(0.23,0.10,0.034),pigment,soot);
    } else if v.style==blood {
        let rays=noise(dir*6.8+seed);
        let drops=smoothstep(0.73,0.79,graininess)*(1.-smoothstep(0.53,0.98,d));
        let pool=1.-smoothstep(0.48-edge,0.48+edge,r-0.8*max(0.,rays-0.58));
        alpha=max(pool,drops);
        let rim=1.-smoothstep(0.33,0.49,r);
        let shine=smoothstep(0.72,0.94,graininess)*smoothstep(0.08,0.38,d)*max(0.,-light);
        pigment*=0.69+0.50*rim+0.3*rays*smoothstep(0.06,0.46,d);
        pigment+=vec3f(0.53,0.33,0.31)*shine;
        gloss=0.28;
    } else if v.style==scuff || v.style==leaves {
        let crumb=saturate(graininess*1.4);
        alpha=(1.-smoothstep(0.05,0.91,r))*crumb;
        pigment*=0.65+0.86*graininess;
    } else if v.style==fracture {
        let a=atan2(dir.y,dir.x+0.00001);
        let web=abs(sin(a*4.+noise(dir*2.)*1.2+d*2.+graininess));
        let spokes=(1.-smoothstep(0.012,0.1+edge,d*web))*(1.-smoothstep(0.36,0.97,d));
        let ring=1.-smoothstep(0.015,0.03+edge,abs(r-0.36));
        let puncture=1.-smoothstep(0.04,0.17,r);
        pigment=mix(pigment,vec3f(0.05,0.12,0.16),puncture);
        alpha=max(puncture,max(spokes,0.67*ring));
        gloss=0.55;
    } else {
        var chip=r;
        if v.style==splinter || v.style==rip {
            let streak=noise(vec2f(2.2,17.)*xy+seed);
            chip=abs(xy.y)*1.13+abs(xy.x)*0.67+streak*0.49-0.25;
        }
        if v.style==dent {
            chip=mix(r,d,0.82);
            gloss=0.64;
        }
        let bevel=0.45-0.51*light+0.3*graininess;
        let core=1.-smoothstep(0.32-edge,0.32+edge,chip);
        let hole=smoothstep(0.49-edge,0.58+edge,chip);
        let rim=mix(pigment*bevel,pigment*0.28,hole);
        let shadow=vec3f(0.027,0.021,0.038);
        pigment=mix(rim,shadow,core);
        alpha=1.-smoothstep(0.54-edge,0.83,chip);
        gloss*=1.-core;
    }
    let opacity=v.pigment.a*alpha;
    if opacity<0.008 {
        discard;
    }
    let shade=sunshine(p+v.normal*1.2);
    return vec4f(illuminate(p,v.normal,v.pixel.xy,pigment,gloss,shade),opacity);
}
