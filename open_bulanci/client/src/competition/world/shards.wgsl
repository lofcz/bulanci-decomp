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

fn sprig(n:u32, corner:vec2f, rotation:vec4f, extent:vec4f, center:vec3f, tint:vec4f, thin:u32) -> Shard {
    let a=(thin+1u)%3u;
    let b=(thin+2u)%3u;
    let seed=extent.w;
    let card=f32(n/12u);
    let angle=seed*6.283185+card*2.39;
    let sincos=vec2f(sin(angle),cos(angle));
    let side=select(1.,-1.,n%12u>=6u);
    let uv=corner*vec2f(side,1.);
    let bend=0.25*sin(angle*1.72);
    let x=0.84*uv.x;
    let y=0.45+0.91*uv.y;
    let spread=vec2f(sincos.x,-sincos.y)*x+sincos.yx*y;
    var local=vec3f(0.);
    local[a]=spread.x;
    local[b]=spread.y;
    local[thin]=((card-1.)*0.56*y+bend*uv.x)*min(3.,min(extent[a],extent[b])/extent[thin]);
    var normal=vec3f(0.);
    normal[thin]=side;
    normal[a]=side*(spread.x*0.65-bend);
    normal[b]=side*(spread.y*0.65+bend);
    let pos=center+spin(local*extent.xyz,rotation);
    return Shard(clip(pos),pos,spin(normal,rotation),tint,uv,leaves,local,fract(seed+card*0.37));
}

fn debris_rim(corner:f32, seed:f32) -> vec3f {
    let a=(corner+seed)*1.04719755;
    let grain_angle=3.*a+19.*seed;
    let radius=0.93+0.14*cos(grain_angle);
    return vec3f(radius*cos(a),radius*sin(a),0.21*sin(grain_angle)+0.14*cos(2.*a));
}

fn rubble(n:u32, rotation:vec4f, extent:vec4f, center:vec3f, tint:vec4f, style:u32) -> Shard {
    let k=f32((n/3u)%6u);
    let face=select(1.,-1.,n>=18u);
    let seed=extent.w;
    let edge1=debris_rim(k,seed)*extent.xyz;
    let edge2=debris_rim(k+face,seed)*extent.xyz;
    let tip=vec3f(sin(seed*29.)*0.31,cos(seed*17.)*0.26,0.96)*extent.xyz*face;
    let rim=select(edge1,edge2,n%3u==2u);
    let local=select(rim,tip,n%3u==0u);
    let normal=normalize(cross(edge1-tip,edge2-tip));
    let pos=center+spin(local,rotation);
    return Shard(clip(pos),pos,spin(normal,rotation),tint,local.xy/extent.xy,style,local,seed);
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
    if style==crater || style==scuff {
        return rubble(n,rotation,extent,center,tint,style);
    }
    if style==leaves {
        return sprig(n,c,rotation,extent,center,tint,thin);
    }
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
    } else if style==dent {
        let x=corner[tall];
        let y=corner[wide];
        let bend=sin(seed*78.);
        corner[wide]=y*(0.68+0.21*x*bend)+0.12*x;
        corner[tall]=x*0.89+0.12*y*cos(seed*19.);
        corner[thin]=0.58*corner[thin]+0.32*x*y*bend;
    } else if style==fracture || style==ceramic {
        let tip=0.5+0.5*corner[tall]*select(-1.,1.,seed<0.5);
        let cut=select(0.61,0.84,style==fracture)*tip;
        corner[wide]=corner[wide]*(0.94-cut)+sin(seed*43.)*cut*0.78;
        corner[tall]*=0.79+0.2*cos(seed*21.+corner[wide]);
        corner[thin]*=0.48;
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
    if v.style==crater || v.style==scuff {
        let grainy=noise((v.local.xy+v.local.z*0.71)*1.3);
        let chips=noise((v.local.yz+v.local.x*0.46)*0.27);
        let stone=v.tint.rgb*(0.54+0.21*v.seed+0.32*grainy+0.25*chips);
        let lit=illuminate(v.pos,face,v.pixel.xy,stone,0.075,sunshine(v.pos+1.25*face));
        return vec4f(lit,v.tint.a);
    }
    if v.style==leaves {
        let uv=v.corner;
        let t=uv.y*0.5+0.5;
        let axis=uv.x+0.14*sin(3.1*t+v.seed*4.);
        let width=abs(axis);
        let rib=abs(fract((t-0.18*width)*5.+0.5)-0.5);
        let fringe=0.66+0.21*rib+0.13*noise(uv*10.+v.seed*71.);
        let taper=sqrt(max(0.,1.-uv.y*uv.y))*fringe;
        let stem=1.-smoothstep(0.02,0.06,width);
        if width>max(taper,0.035) {discard;}
        let vein=(1.-smoothstep(0.025,0.084,rib))*smoothstep(0.,0.17,t);
        let shade=mix(vec3f(0.34,0.68,0.45),vec3f(1.17,1.21,0.7),v.seed);
        let blade=shade*v.tint.rgb*(0.62+0.48*t+0.2*vein+0.21*width);
        let sap=mix(blade,vec3f(0.71,0.81,0.34),stem*0.78);
        let exposure=sunshine(v.pos+1.25*face);
        let color=illuminate(v.pos,face,v.pixel.xy,sap,0.22,exposure);
        return vec4f(color+sap*0.19,v.tint.a);
    }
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
    if v.style==ceramic {
        let chips=noise((v.local.xy+v.local.z*0.58)*0.84);
        let rim=smoothstep(0.65,0.96,side+0.18*chips);
        let clay=mix(v.tint.rgb*vec3f(0.77,0.56,0.57),vec3f(1.,0.74,0.49),rim);
        let glaze=clay*(0.66+0.18*v.seed+0.29*chips);
        let lit=illuminate(v.pos,face,v.pixel.xy,glaze,0.4-rim*0.33,sunshine(v.pos+1.25*face));
        return vec4f(lit,v.tint.a);
    }
    if v.style==dent {
        let p=v.local;
        let grainline=noise(vec2f(p.x*0.11,p.y*1.57+p.z*2.35));
        let scratch=smoothstep(0.73,0.92,grainline);
        let scraped=max(0.7*scratch,edge);
        let steel=v.tint.rgb*(0.34+0.48*v.seed+0.22*grainline);
        let filing_color=mix(steel,vec3f(0.82,0.89,0.99),scraped);
        let lit=illuminate(v.pos,face,v.pixel.xy,filing_color,0.91,sunshine(v.pos+1.25*face));
        return vec4f(lit+0.16*scraped,v.tint.a);
    }
    let glass=v.style==fracture;
    let scale=vec2f(0.26);
    let mottling=noise((v.local.xy+v.local.z*0.68)*scale);
    let shine=select(0.12,0.84,glass);
    let base=v.tint.rgb*(0.78+0.29*mottling+0.36*edge);
    var lit=illuminate(v.pos,face,v.pixel.xy,base,shine,sunshine(v.pos+1.25*face));
    if glass {
        let flint=1.-abs(dot(face,scene.eye.xyz));
        lit+=mix(scene.haze.rgb,vec3f(1.),0.86)*(flint*flint*0.55+edge*0.36);
    }
    let opacity=select(v.tint.a,v.tint.a*(0.55+0.45*edge),glass);
    return vec4f(lit,opacity);
}
