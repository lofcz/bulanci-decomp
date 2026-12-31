struct Shard {
    @builtin(position) pixel:vec4f,
    @location(0) pos:vec3f,
    @location(1) normal:vec3f,
    @location(2) @interpolate(flat) tint:vec4f,
    @location(3) corner:vec2f,
    @location(4) @interpolate(flat) style:u32,
    @location(5) local:vec3f,
    @location(6) @interpolate(flat) seed:f32,
}

fn spin(p:vec3f, rotation:vec4f) -> vec3f {
    let v=2.*cross(rotation.xyz,p);
    return p+rotation.w*v+cross(rotation.xyz,v);
}

fn padding(n:u32, rotation:vec4f, extent:vec4f, center:vec3f, tint:vec4f, thin:u32) -> Shard {
    let a=(thin+1u)%3u;
    let b=(thin+2u)%3u;
    let seed=extent.w;
    let face=select(1.,-1.,n>=18u);
    let ring=select(1.,0.,n%3u==0u);
    let corner=f32((n/3u)%6u)+select(0.,face,n%3u==2u);
    let angle=(corner+seed)*1.04719755;
    let radial=vec2f(cos(angle),sin(angle));
    let irregular=1.04+0.12*sin(3.*angle+seed*21.);
    let uv=ring*radial*irregular;
    let bend=0.36*sin(2.*angle+seed*15.)+0.16*cos(3.*angle);
    var local=vec3f(0.);
    local[a]=uv.x;
    local[b]=uv.y;
    local[thin]=face*(1.-ring)+ring*bend;
    var fabric_normal=vec3f(0.);
    fabric_normal[thin]=face;
    fabric_normal[a]=uv.x*0.58;
    fabric_normal[b]=uv.y*0.58;
    let pos=center+spin(local*extent.xyz,rotation);
    let normal=normalize(spin(fabric_normal,rotation));
    return Shard(clip(pos),pos,normal,tint,uv,rip,vec3f(uv*vec2f(extent[a],extent[b]),ring),seed);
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
    var corner=normal+tangent*c.x+cross(normal,tangent)*c.y;
    let seed=extent.w;
    let thin=select(select(1u,0u,extent.x<extent.y),2u,extent.z<min(extent.x,extent.y));
    if style==rip {
        return padding(n,rotation,extent,center,tint,thin);
    }
    let a=(thin+1u)%3u;
    let b=(thin+2u)%3u;
    let tall=select(a,b,style==splinter && extent[a]<extent[b]);
    let wide=select(b,a,style==splinter && extent[a]<extent[b]);
    if style==splinter {
        let grain_sign=select(-1.,1.,seed>0.5);
        let point=0.5+0.5*corner[tall]*grain_sign;
        let slender=0.5+0.5*sin(seed*41.);
        let notch=0.12*cos(seed*8.)*corner[wide]+0.07*corner[thin];
        corner[tall]=corner[tall]*0.89+notch;
        let taper=point*(0.13+0.66*slender);
        corner[wide]=corner[wide]*(0.92-0.47*slender)*(1.-taper)+0.22*taper*grain_sign;
        corner[thin]*=0.94;
    } else if style==fracture || style==crater {
        let tip=0.5+0.5*corner[tall]*select(-1.,1.,seed<0.5);
        let cut=select(0.17,0.84,style==fracture)*tip;
        corner[wide]=corner[wide]*(0.94-cut)+sin(seed*43.)*cut*0.78;
        corner[tall]*=0.79+0.2*cos(seed*21.+corner[wide]);
        corner[thin]*=select(0.92,0.48,style==fracture);
    }
    let local=corner*extent.xyz;
    let pos=center+spin(local,rotation);
    let uvw=select(local,vec3f(local[tall],local[wide],local[thin]),style==splinter);
    let uv=select(c,vec2f(corner[tall],corner[wide]),style==splinter);
    return Shard(clip(pos),pos,spin(normal,rotation),tint,uv,style,uvw,seed);
}

@fragment
fn filings(v:Shard) -> @location(0) vec4f {
    let face=normalize(v.normal);
    if v.style==rip {
        let uv=v.local.xy;
        let fibers=noise(uv*1.1+v.seed*71.);
        let cotton=smoothstep(0.35,0.88,v.seed);
        let tuft=0.6*noise(uv*0.68)+0.4*noise(uv*0.26+v.seed*24.);
        let cut=0.58+0.29*tuft+0.10*fibers;
        let axis=select(uv.x,uv.y,abs(v.corner.x)>abs(v.corner.y));
        let thread=grain(vec2f(floor(axis*2.7),v.seed));
        let fringe=smoothstep(cut-0.09,cut+0.04,v.local.z);
        if v.local.z>cut+thread*0.23 {discard;}
        let warp=cos(uv.x*6.6)*sin(uv.y*6.6);
        let tint=mix(v.tint.rgb*vec3f(0.75,0.64,0.55),vec3f(1.,0.985,0.91),cotton);
        let albedo=mix(tint,vec3f(0.98,0.93,0.8),fringe*0.57)*(0.79+0.26*tuft+0.085*warp);
        let soft=illuminate(v.pos,face,v.pixel.xy,albedo,0.018,sunshine(v.pos+1.25*face));
        let fuzz=0.075+0.105*(1.-abs(dot(face,scene.eye.xyz)));
        let coverage=1.-fringe*(0.68-0.37*thread);
        return vec4f(soft+albedo*fuzz,v.tint.a*coverage);
    }
    if v.style==splinter {
        let jag=noise(vec2f(v.local.x*0.15+v.seed*31.,v.local.y*1.76+v.local.z*0.53));
        let grainline=sin((v.local.y+v.local.z*0.45)*6.8+1.6*jag);
        let vein=noise(vec2f(v.local.x*0.028,v.local.y*0.77)+v.seed*117.);
        let rough=smoothstep(0.54,0.96,abs(v.corner.x));
        let core=v.tint.rgb*vec3f(0.64,0.56,0.48);
        let exposed=v.tint.rgb*vec3f(1.,1.16,1.27);
        let base=mix(core,exposed,rough*0.88+0.12*v.seed)*(0.65+0.4*vein+0.19*jag+0.095*grainline);
        let lit=illuminate(v.pos,face,v.pixel.xy,base,0.03,sunshine(v.pos+1.25*face));
        return vec4f(lit,v.tint.a);
    }

    let side=max(abs(v.corner.x),abs(v.corner.y));
    let edge=smoothstep(0.82,1.,side);
    let metal=v.style==dent;
    let glass=v.style==fracture;
    let scale=vec2f(0.26);
    let mottling=noise((v.local.xy+v.local.z*0.68)*scale);
    let shine=select(0.12,0.84,glass||metal);
    let base=v.tint.rgb*(0.78+0.29*mottling+0.36*edge);
    var lit=illuminate(v.pos,face,v.pixel.xy,base,shine,sunshine(v.pos+1.25*face));
    if glass {
        let flint=1.-abs(dot(face,scene.eye.xyz));
        lit+=mix(scene.haze.rgb,vec3f(1.),0.86)*(flint*flint*0.55+edge*0.36);
    }
    let opacity=select(v.tint.a,v.tint.a*(0.55+0.45*edge),glass);
    return vec4f(lit,opacity);
}
