struct Shard {
    @builtin(position) pixel:vec4f,
    @location(0) pos:vec3f,
    @location(1) @interpolate(flat) normal:vec3f,
    @location(2) @interpolate(flat) tint:vec4f,
    @location(3) corner:vec2f,
    @location(4) @interpolate(flat) style:u32,
    @location(5) local:vec3f,
}

fn spin(p:vec3f, rotation:vec4f) -> vec3f {
    let v=2.*cross(rotation.xyz,p);
    return p+rotation.w*v+cross(rotation.xyz,v);
}

@vertex
fn shard(@builtin(vertex_index) n:u32, @location(0) rotation:vec4f,
         @location(1) extent:vec4f, @location(2) center:vec3f, @location(3) tint:vec4f,
         @location(4) style:u32) -> Shard {
    let corners=array<vec2f,6>(
        vec2f(-1.,-1.),vec2f(1.,-1.),vec2f(1.,1.),
        vec2f(-1.,-1.),vec2f(1.,1.),vec2f(-1.,1.)
    );
    let axis=n/12u;
    var normal=vec3f(0.);
    normal[axis]=select(1.,-1.,n%12u>=6u);
    var tangent=vec3f(0.);
    tangent[(axis+1u)%3u]=1.;
    let c=corners[n%6u];
    let local=(normal+tangent*c.x+cross(normal,tangent)*c.y)*extent.xyz;
    let pos=center+spin(local,rotation);
    return Shard(clip(pos),pos,spin(normal,rotation),tint,c,style,local);
}

@fragment
fn filings(v:Shard) -> @location(0) vec4f {
    let face=v.normal;
    let side=max(abs(v.corner.x),abs(v.corner.y));
    let edge=smoothstep(0.82,1.,side);
    let wood=v.style==splinter;
    let metal=v.style==dent;
    let glass=v.style==fracture;
    let scale=select(vec2f(0.26,0.26),vec2f(0.09,0.84),wood);
    let mottling=noise((v.local.xy+v.local.z*0.68)*scale);
    let shine=select(0.12,0.84,glass||metal);
    let base=v.tint.rgb*(0.78+0.29*mottling+0.36*edge);
    var lit=illuminate(v.pos,face,v.pixel.xy,base,shine,sunshine(v.pos+1.25*face));
    if glass {
        let flint=1.-abs(dot(face,scene.eye.xyz));
        lit+=mix(scene.haze.rgb,vec3f(1.),0.86)*(flint*flint*0.55+edge*0.49);
    }
    let opacity=select(v.tint.a,v.tint.a*(0.55+0.45*edge),glass);
    return vec4f(lit,opacity);
}
