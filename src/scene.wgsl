struct Params {
    // t, daylight, east-west wind, sky index
    world: vec4f,
    ui: vec4f,
    climate: vec4f,
    orbit: vec4f,
    zenith: vec4f,
    horizon: vec4f,
    sun: vec4f,
    // Integrated wind travel, wave phase, force and gust pulse.
    flow: vec4f,
    effects: array<vec4f, 8>,
    snow: array<vec4f, 64>,
}
@group(0) @binding(0) var<uniform> p: Params;
@group(0) @binding(1) var town: texture_2d<f32>;
@group(0) @binding(2) var filtering: sampler;
struct Vertex { @builtin(position) pos: vec4f, @location(0) uv: vec2f }
@vertex fn vs(@builtin(vertex_index) i: u32) -> Vertex {
    let uv=vec2f(f32((i<<1u)&2u),f32(i&2u));
    return Vertex(vec4f(uv*vec2f(2,-2)+vec2f(-1,1),0,1),uv);
}
fn pixel(uv: vec2f) -> vec4f {
    return textureSampleLevel(town,filtering,uv,0.);
}
fn hash(a:vec2f)->f32{
    var b=fract(a.xyx*0.1031);
    b+=dot(b,b.yzx+33.33);
    return fract((b.x+b.y)*b.z);
}
fn noise(v:vec2f)->f32{
    let a=floor(v);
    let f=smoothstep(vec2f(0.),vec2f(1.),fract(v));
    return mix(mix(hash(a),hash(a+vec2f(1,0)),f.x),mix(hash(a+vec2f(0,1)),hash(a+1.),f.x),f.y);
}
// Tile-local precipitation, with parallax between the two layers.
fn weather(st:vec2f,t:f32,wind:f32,snow:bool,amount:f32,hail:bool)->f32{
    let storm=p.flow.z;
    let fine=p.climate.w==309.;
    let drift=wind*select(0.026,0.073,snow);
    let fall=select(select(315.,174.,fine),select(48.,255.,hail),snow||hail);
    var v=vec2f(st.x-st.y*drift,st.y-t*fall);
    if snow { v.x+=(5.+7.*storm)*sin(v.y*0.06+t*1.7)+4.*sin(t*2.1+st.y*0.03); }
    let cell=vec2f(17.,select(37.,21.,snow))/max(1.,p.climate.x);
    let id=floor(v/cell);
    if hash(id+0.89)>amount {return 0.;}
    let n=hash(id);
    var offset=fract(v/cell)*cell-(0.25+0.5*vec2f(n,hash(id+7.1)))*cell;
    if snow || hail {offset.x+=offset.y*drift;}
    let d=abs(offset);
    if hail {
        return (1.-smoothstep(0.9,1.6+n,length(d)))*(0.85+0.15*n);
    }
    if snow {
        let radius=0.43+n*n*(0.88+amount*0.89);
        return (1.-smoothstep(radius*0.29,radius+0.36,length(d)))*(0.6+0.39*n);
    }
    return (1.-smoothstep(0.02,0.38+amount*0.35,d.x))*(1.-smoothstep(0.3,1.8+amount*3.8+n*5.,d.y))*(0.29+0.45*n);
}

// Each leaf has a separate rotating plane, curved midrib and flutter phase.
fn foliage(st:vec2f,t:f32,near:f32,autumn:bool,wet:bool)->vec4f{
    let force=p.flow.z;
    let tile=mix(vec2f(69.,62.),vec2f(102.,90.),near);
    let travel=vec2f(p.flow.x*(3.8+near*2.7), t*(11.+9.*near)+p.flow.y*2.);
    let pos=st-travel;
    let id=floor(pos/tile)+near*39.;
    let seed=hash(id);
    let count=(0.19+0.74*min(p.sun.w/19.,1.))*select(1.,0.46,wet);
    if hash(id+13.)>count {return vec4f(0.);}
    let phase=6.283*seed+t*(1.13+0.68*seed)+p.flow.y*0.84;
    let origin=0.30+vec2f(hash(id+6.),hash(id+9.))*0.40;
    var d=(fract(pos/tile)-origin)*tile;
    d.x-=sin(phase)*(8.+6.*near);
    d.y-=cos(phase*1.63)*(3.+6.*force);
    if dot(d,d)>100. {return vec4f(0.);}
    let angle=phase*0.83+0.68*sin(phase*1.81);
    let turn=vec2f(cos(angle),sin(angle));
    let size=(2.0+2.4*near+seed*1.6)*select(0.72,1.,autumn);
    let x=dot(d,turn)/size;
    let y=dot(d,vec2f(-turn.y,turn.x))/size+0.15*(x*x-0.4);
    let wide=(0.16+0.34*abs(sin(phase*1.4)))*(1.-x*x);
    let edge=0.43/size;
    let shape=1.-smoothstep(-edge,edge,abs(y)-wide);
    let vein=(1.-smoothstep(0.,0.12,abs(y)))*smoothstep(-0.82,0.25,x);
    let maple=mix(vec3f(0.69,0.145,0.046),vec3f(1.,0.73,0.12),hash(id+12.));
    let petal=mix(vec3f(0.96,0.41,0.58),vec3f(1.,0.89,0.84),seed);
    let color=select(petal,maple,autumn)*(0.92+0.12*sin(phase)+0.12*sign(y))+vein*0.19;
    return vec4f(color,shape*(0.81+0.18*near));
}
fn height(i:u32)->f32{return p.snow[i/4u][i%4u];}
// Moving ribbons of mist, flecks of starlight and a forked stroke of lightning.
fn bolt(y:f32,seed:f32)->f32 {
    let v=vec2f(seed,y);
    return 0.145*(noise(v*vec2f(1.,10.))-0.5)
        +0.050*(noise(v*vec2f(1.,49.))-0.5)
        +0.023*(noise(v*vec2f(1.,156.))-0.5)
        +0.008*(noise(v*vec2f(1.,365.))-0.5);
}
fn flashStroke(uv:vec2f,seed:f32)->f32{
    let start=0.37+0.23*hash(vec2f(seed,7.));
    let u=uv.x-start;
    let spine=u-bolt(uv.y,seed)-0.13*uv.y;
    var dist=abs(spine);
    for(var j=0;j<3;j++){
        let origin=0.12+0.097*f32(j);
        let branch=uv.y-origin;
        if branch>=0. && branch<0.12 {
            let dir=select(-1.,1.,j==1);
            let root=bolt(origin,seed)+0.13*origin;
            let twig=bolt(uv.y,seed+2.)-bolt(origin,seed+2.);
            dist=min(dist,abs(u-root-dir*branch*1.09-0.46*twig)*2.25+0.014*branch);
        }
    }
    return ((1.-smoothstep(0.00045,0.0027,dist))+0.42*exp(-dist*76.))
      *smoothstep(0.04,0.19,uv.y)*(1.-smoothstep(0.41,0.57,uv.y));
}
fn stars(uv:vec2f,t:f32)->f32{
    let cell=uv*vec2f(48.*p.orbit.w,48.);
    let tile=floor(cell);
    let seed=hash(tile);
    if seed<0.79 {return 0.;}
    let d=fract(cell)-0.16-0.68*vec2f(hash(tile+8.),hash(tile+12.));
    let r=length(d);
    let star=1.-smoothstep(0.012,0.065+0.064*pow(seed,24.),r);
    let tips=exp(-min(abs(d.x),abs(d.y))*53.-r*7.)*smoothstep(0.97,1.,seed);
    return (star+tips)*(0.65+0.30*sin(t*(1.1+seed)+seed*316.));
}
// An inclined ribbon of diffuse starlight, with drifting granular dust.
fn milkyWay(uv:vec2f,t:f32)->vec3f {
    let q=vec2f(uv.x*p.orbit.w,uv.y);
    let band=uv.y-0.50+uv.x*0.42+0.018*sin(t*0.016);
    let dust=noise(33.*q)+0.46*noise(q*85.)+0.23*noise(q*146.);
    let offset=band+0.060*(dust-0.86);
    let veil=exp(-102.*offset*offset);
    let seam=1.-0.65*exp(-2150.*(offset-0.009)*(offset-0.009));
    let specks=hash(floor(q*860.));
    let spark=smoothstep(0.985,1.,specks)*(0.37+0.28*sin(uv.y*810.+t));
    return veil*(vec3f(0.13,0.16,0.27)*dust*seam+vec3f(0.07,0.023,0.07)*dust+spark);
}
// One short, tapered trail at a time. Vary the origin on each pass.
fn meteor(uv:vec2f,t:f32)->vec3f {
    let group=floor(t/18.);
    let age=t-group*18.-1.1;
    if age<0. || age>1.35 {return vec3f(0.);}
    let origin=vec2f(0.60+hash(vec2f(group,2.))*0.21,0.105+0.10*hash(vec2f(group,5.)));
    return trail(uv-origin,age);
}
fn trail(offset:vec2f,age:f32)->vec3f {
    let delta=offset+age*vec2f(0.54,-0.275);
    let along=dot(delta,vec2f(0.891,-0.454));
    let across=dot(delta,vec2f(0.454,0.891));
    let tail=exp(-abs(across)*760.-abs(along)*12.)*smoothstep(-0.003,0.,along);
    let head=exp(-length(delta*vec2f(p.orbit.w,1.))*220.);
    return vec3f(0.71,0.89,1.)*(head+tail)*smoothstep(0.,0.3,age)*(1.-smoothstep(0.8,1.35,age));
}
// Keep the lake and the skiff in frame on both the narrow dashboard and full screen.
fn scroll(uv:vec2f, pos:vec2f, field:f32, foam:f32, wish:vec3f, flash:f32)->vec3f {
    let t=p.world.x;
    let sky=i32(p.world.w);
    let unit=vec2f(p.orbit.w,1.);
    let panel=1.-smoothstep(0.86,1.28,unit.x);
    let st=uv*unit;
    let paper=vec3f(0.965,0.95,0.91);
    let size=vec2f(1.-0.31*panel,1.+0.42*panel);
    let coord=(uv-vec2f(0.5,0.704))*size+vec2f(0.5-0.044*panel,0.68);
    let lake=smoothstep(0.68,0.72,coord.y)*smoothstep(0.76,0.78,coord.y+0.1*smoothstep(0.35,0.59,coord.x));
    let boat=1.-smoothstep(0.04,0.066,length((coord-vec2f(0.64,0.834))*vec2f(1.,1.6)));
    let ink=pixel(coord+(pos-uv)*size*lake*(1.-boat)).rgb;
    let grain=hash(floor(st*1200.))-0.5;
    let pulp=noise(st*153.)+0.45*noise(st*391.)-0.725;
    let visible=select(0.,select(1.,1.-smoothstep(0.12,0.91,p.zenith.w),sky==1),sky<=1);
    let daylight=p.orbit.x<1.;
    let arc=fract(p.orbit.x);
    let style=p.ui.z;
    let light=p.world.y;
    let noon=sin(arc*3.141593);
    let evening=smoothstep(0.54,0.98,arc);
    let morning=1.-smoothstep(0.24,0.49,arc);

    let sun=vec2f(mix(0.19+0.62*arc,0.29+0.42*arc,panel),0.255-0.112*noon+panel*(0.135+0.053*noon));
    let v=st-sun*unit;
    let r=length(v);
    let radius=(0.091-0.014*noon)*(1.-0.14*panel);
    let d=(r+0.003*pulp+0.001*grain)/radius;
    let luma=dot(ink,vec3f(0.27,0.59,0.14));
    let mist=noise(coord*vec2f(6.,24.)-vec2f(p.flow.x*0.016,t*0.015));
    let edge=smoothstep(-0.02,0.16,coord.y)*(1.-smoothstep(0.87,0.99,coord.y));
    let fade=mix(1.,edge,panel);
    var base=mix(paper,ink,fade);
    let haze=smoothstep(0.35,0.6,coord.y)*(1.-smoothstep(0.59,0.7,coord.y));
    base=mix(base,paper,haze*mist*0.23*luma);
    let season=i32(p.climate.z);
    if season==1 || season==2 { base+=vec3f(-0.018,0.026,0.)*fade*luma*(1.-luma)*3.; }
    if season==3 { base=mix(base,vec3f(luma)*vec3f(1.13,1.,0.87),0.44*fade); }
    let warm=vec3f(1.,0.81,0.56);
    var day=base*mix(vec3f(0.74,0.81,0.88),vec3f(1.),visible);
    day=mix(day,vec3f(luma)*warm,evening*0.36*fade);
    let darkDay=base*vec3f(0.42,0.54,0.62)+vec3f(0.03,0.04,0.055);
    day=mix(darkDay,day,style);
    var night=base*mix(vec3f(0.16,0.24,0.34),vec3f(0.39,0.48,0.59),style)+vec3f(0.012,0.024,0.045);
    let skyWash=mix(night,day,light);
    day=skyWash;
    night=skyWash;
    let halo=exp(-0.48*d*d)*(0.86+0.28*field+0.15*pulp);
    let tint=mix(vec3f(1.,0.48,0.34),vec3f(1.,0.60,0.25),evening);
    day=mix(day,tint,halo*(0.30*morning+0.58*evening)*visible);
    day+=vec3f(0.07,0.053,0.032)*halo*noon*visible;
    let disk=1.-smoothstep(0.96,1.035,d);
    let red=vec3f(0.91,0.22,0.12)+vec3f(0.05,0.19,0.15)*smoothstep(-0.7,0.85,v.y/radius);
    let pigment=mix(mix(vec3f(1.,1.,0.95),vec3f(1.,0.94,0.74),evening),red,morning);
    let rim=exp(-abs(d-1.)*9.);
    day-=vec3f(0.01,0.12,0.23)*rim*visible;
    day=mix(day,pigment+0.065*pulp+0.034*grain,disk*visible);
    // A broken wash passes in front of the lower limb.
    let q=vec2f(v.x*7.-p.flow.x*0.018,v.y*33.+0.13*sin(t*0.25));
    let cloud=noise(q)+0.52*noise(q*2.9)+0.26*noise(q*7.)+0.11*pulp;
    let band=exp(-pow(abs((v.y/radius-0.63+0.26*(cloud-0.9))*2.55),2.)-v.x*v.x*15.);
    let wash=smoothstep(0.53,1.35,cloud)*band;
    day=mix(day,vec3f(0.31,0.33,0.36)+evening*0.09,wash*(0.48+0.31*evening));
    let glint=exp(-abs(v.x)*17.)*lake*(1.-boat)*luma*noise(st*vec2f(36.,460.)+vec2f(0.,t*0.7));
    day+=mix(vec3f(0.22,0.075,0.025),vec3f(0.24,0.19,0.11),1.-morning)*glint*visible;

    let moon=vec3f(1.,0.95,0.81);
    let phase=6.2831853*p.ui.w;
    let normal=v/radius;
    let lit=dot(vec2f(normal.x,sqrt(max(0.,1.-dot(normal,normal)))),vec2f(-sin(phase),-cos(phase)));
    night+=moon*visible*(0.13*halo+0.16*rim+disk*0.72*smoothstep(-0.05,0.05,lit))*(1.-wash*0.8);
    night+=moon*glint*visible*0.24;
    night+=(stars(uv,t)*0.48+meteor(uv,t)+wish)*p.orbit.z*visible*(1.-smoothstep(0.12,0.39,coord.y))*(1.-disk);
    var c=select(night,day,daylight)+grain*0.016+pulp*0.012;
    c+=foam*lake*0.14;
    if flash>0. { c+=flash*vec3f(0.61,0.68,0.8)*(0.21+flashStroke(uv,floor((t+7.)/9.))); }
    return c;
}
@fragment fn fs(v:Vertex)->@location(0) vec4f {
    let uv=v.uv;
    let t=p.world.x;
    let sky=i32(p.world.w);
    let code=i32(p.climate.w);
    let light=p.world.y;
    let wind=p.world.z;
    let force=p.flow.z;
    let travel=p.flow.x;
    let waveTime=p.flow.y;
    let rain=sky==2 || sky==5 || code==404;
    let snow=sky==3;
    let dusty=code==504 || code==503 || code==507;
    let showers=code==300 || code==407;
    let amount=p.climate.x*select(1.,0.56+0.44*sin(t*0.69),showers);
    let aspect=p.orbit.w;
    let season=i32(p.climate.z);
    let units=vec2f(aspect*510.,510.);
    let st=uv*units;
    let below=uv.y>=0.704;
    let sumi=p.climate.y==3.;
    let river=below && (sumi || pixel(uv).a<1.);
    var pos=uv;
    var foam=0.;
    var sparks=0.;
    var leaf=false;
    var wish=vec3f(0.);
    if force>0.001 && !below {
        let branch=smoothstep(0.,0.205,uv.x*aspect)*(1.-smoothstep(0.21,0.30,uv.x*aspect))
            *smoothstep(0.18,0.27,uv.y)*(1.-smoothstep(0.39,0.485,uv.y));
        let sway=sin(2.12*t+waveTime+uv.x*4.)+0.39*sin(t*4.2+uv.y*9.);
        pos.y+=branch*force*(0.008*sway+0.003*p.flow.w);
        pos.x-=branch*(0.00036*wind+0.004*force*sway);
    }
    if code==900 && light>0. {
        pos.x+=0.00066*light*sin(uv.y*127.+t*2.5+uv.x*12.)*smoothstep(0.35,0.58,uv.y);
    }
    if river {
        pos.x+=(0.0004+0.0045*force)*sin(st.y*1.53+2.*waveTime+sin(st.x*0.03+t));
        pos.y+=(0.0003+0.0037*force)*sin(st.y*0.35-waveTime*1.6+st.x*0.045);
        if rain {
            let tile=uv*vec2f(13.,53.);
            let id=floor(tile);
            let phase=fract(hash(id)+t*1.15);
            let center=vec2f(0.33)+0.34*vec2f(hash(id+4.),hash(id+2.));
            let ring=length(fract(tile)-center);
            let edge=abs(ring-phase*0.4);
            if hash(id+1.)<amount*0.68 {
                foam+=(1.-smoothstep(0.014,0.052,edge))*phase*(1.-phase)*0.83;
            }
        }
    }
    for(var i=0u;i<8u;i++){
        let e=p.effects[i];
        let age=t-e.z;
        if age>1.8 || age<0. {continue;}
        let d=st-e.xy*units;
        if e.w==4. && age<1.35 {
            let dir=select(-1.,1.,e.x>0.5);
            wish+=trail((uv-e.xy)*vec2f(dir,1.),age);
        }
        if e.w==0. && river {
            let dist=length(d*vec2f(1.,2.6));
            let delta=dist-age*46.;
            let wave=(1.-smoothstep(0.,15.,abs(delta)))*(1.-age/1.8);
            pos.y+=wave*sin(delta*0.55)*0.009;
            foam+=wave*max(0.,cos(delta*0.55))*0.72;
        }
        if e.w==5. {
            // A click behaves like a drop of ink on xuan paper. The outer
            // broken ring and scattered wet dots fade at different speeds.
            let dist=length(d*vec2f(1.,1.18));
            let radius=age*74.;
            let ring=(1.-smoothstep(0.,7.,abs(dist-radius)))*(1.-age/1.8);
            let wash=(1.-smoothstep(0.,42.,dist))*(1.-age/1.8);
            let grainInk=noise(d*0.14+vec2f(e.z*3.1,e.z*1.7));
            foam+=ring*(0.65+0.35*grainInk);
            pos+=vec2f(0.0002*sin(age*8.),0.00015*cos(age*7.))*wash;
        }
        if e.w==2. && abs(d.x)<22. && abs(d.y)<28. {
            pos.x+=sin(13.*age)*exp(-2.4*age)*(d.y+20.)*0.00047*(1.-smoothstep(12.,22.,abs(d.x)));
        }
        if (e.w==1. || e.w==3.) && abs(d.x)<81. && abs(d.y)<119. {
            for(var j=0u;j<21u;j++){
                let n=hash(vec2f(f32(j),e.x));
                var trajectory=vec2f((n-0.5)*150.,-60.-hash(vec2f(f32(j),e.y))*143.)*age+vec2f(0.,225.*age*age);
                if e.w==3. { trajectory=vec2f((n-0.5)*80.*age+8.*sin(age*5.+n*40.),age*(36.+60.*n)); }
                let q=abs(d-trajectory);
                if age<1.6 {sparks=max(sparks,1.-smoothstep(0.55,1.6,length(q)));leaf=e.w==3.;}
            }
        }
    }
    let base=pixel(select(pos,uv,below));
    var c=base.rgb/max(base.a,0.0001);
    let night=p.orbit.z;
    let open=(1.-base.a)*(1.-smoothstep(0.698,0.703,uv.y));
    let q=(uv-vec2f(travel*0.00165,waveTime*0.0011))*vec2f(6.7,19.);
    let field=0.55*noise(q)+0.3*noise(q*2.7)+0.15*noise(q*6.1);
    let glow=p.horizon.xyz;
    let porcelain=mix(vec3f(0.957,0.976,0.952),vec3f(1.,0.962,0.884),
        clamp((glow.r-glow.b)*1.65,0.,1.));
    let sun=p.sun.xyz;
    let sunPos=p.orbit.xy+vec2f(0.,0.11*(1.-p.ui.y));
    let moonPos=vec2f(0.585,0.257);
    let moonlight=vec3f(0.78,0.89,1.);
    let sunFade=p.ui.y;
    let cover=p.zenith.w;
    let visible=select(select(0.,1.-smoothstep(0.06,0.92,cover),sky==1 && code!=104),1.,sky==0);
    let foreground=select(0.,1.,p.ui.x<0.5);
    let upper=1.-smoothstep(0.16,0.395,uv.y);
    let margins=1.-smoothstep(0.32,0.64,uv.x)+smoothstep(0.59,0.83,uv.x);
    let shade=foreground*upper*(0.53+0.47*margins);
    let boltTime=fract((t+7.)/9.)*9.;
    let boltPower=select(0.,(1.-smoothstep(0.03,0.47,boltTime)),sky==5);
    if sumi {
        c=scroll(uv,pos,field,foam,wish,boltPower);
        // Wet black pigment blooms from a pointer press, with a dense core
        // and a feathered edge that settles into the paper.
        let inkBloom=smoothstep(0.02,0.36,foam);
        c=mix(c,vec3f(0.035,0.043,0.046),inkBloom*0.32);
    } else {
    let watercolor=vec3f(0.73,0.74,0.77)+glow*0.30;
    let lum=dot(c,vec3f(0.27,0.58,0.15));
    let saturated=smoothstep(0.10,0.32,c.r-c.b);
    let paperTint=mix(watercolor,vec3f(1.),saturated);
    let ink=mix(c,vec3f(lum),select(0.08,0.4,sky>=2));
    let fogBand=smoothstep(0.44,0.6,uv.y)*(1.-smoothstep(0.64,0.732,uv.y));
    let fibers=noise(uv*vec2f(95.,130.))+noise(uv*vec2f(214.,48.))-1.;
    let cool=mix(vec3f(0.34,0.405,0.49),vec3f(0.89,0.915,0.93),max(light,0.39*p.ui.y));
    c=ink*paperTint*cool+lum*glow*0.18;
    c=mix(c,base.rgb/max(base.a,0.001),saturated);
    c+=vec3f(0.91,0.97,1.)*fibers*0.046*smoothstep(0.08,0.32,lum);
    let fogTint=mix(glow,vec3f(0.85,0.9,1.),0.20);
    let mist=smoothstep(0.32,0.86,noise(q*vec2f(0.88,1.54)+0.24*field)+0.21*field);
    c=mix(c,fogTint,fogBand*mist*select(0.23,0.64,sky==4));
    let distance=smoothstep(0.32,0.74,lum)*(1.-smoothstep(0.48,0.72,uv.y));
    let sunset=vec3f(1.,0.57,0.26)*sunFade*(1.-light)*visible;
    let scattering=exp(-length((uv-sunPos)*vec2f(aspect,1.))*4.);
    c=mix(c,glow+sunset*scattering*0.5,distance*0.31*(1.-saturated));
    c+=sunset*scattering*0.31*lum;
    if snow {
        let frost=(0.09+light*0.24)*smoothstep(0.04,0.42,lum);
        c=mix(c,vec3f(0.88,0.93,0.99),frost*(1.-saturated));
    }
    if open>0. {
        let pt=uv;
        let skyY=clamp(pt.y*1.82,0.,1.);
        var air=mix(p.zenith.xyz,glow,pow(skyY,1.28));
        if p.ui.z>0.5 {
            // Tint the sky behind the sun, moon and branches, keeping their silhouettes.
            let haze=1.-smoothstep(0.085,0.45,pt.y+0.11*(field-0.5));
            air=mix(air,porcelain,foreground*(0.10+0.80*haze));
        }
        let ds=(pt-sunPos)*vec2f(aspect,1.);
        let sr=length(ds);
        let radius=0.037+0.013*(1.-light);
        let shine=exp(-sr*7.)*0.47+0.24*exp(-sr*24.);
        let disk=1.-smoothstep(radius-0.001,radius+0.001,sr);
        air+=shine*sun*visible*sunFade;
        air=mix(air,sun,disk*visible*sunFade);
        if night>0. && visible>0. {
            let dm=(pt-moonPos)*vec2f(aspect,1.);
            let mr=length(dm);
            let moonR=0.028;
            let moon=(1.-smoothstep(moonR-0.001,moonR+0.001,mr))*
                smoothstep(moonR-0.001,moonR+0.001,length(dm-vec2f(0.48,-0.28)*moonR));
            let starfield=uv;
            let drift=uv+vec2f(t*0.00036,0.);
            let clearPaper=foreground*p.ui.z;
            let halo=exp(-mr*16.);
            air=mix(air,vec3f(0.18,0.31,0.51),clearPaper*night*visible*0.72*exp(-mr*7.));
            air+=night*visible*(milkyWay(starfield,t)*(1.-clearPaper*0.52)+meteor(starfield,t)+wish);
            air+=(moonlight*(moon*0.92+(0.23-clearPaper*0.15)*halo)+stars(drift,t)*(1.-skyY*0.42)*smoothstep(moonR,moonR+0.032,mr))*night*visible;
        }
        let band=smoothstep(0.66-cover*0.56,0.95-cover*0.37,field);
        let cloud=mix(p.zenith.xyz,glow,0.39+0.57*skyY)+light*0.16;
        let cloudInk=select(1.,0.26+0.74*smoothstep(0.1,0.42,pt.y),p.ui.z>0.5 && foreground>0.);
        air=mix(air,cloud,band*select(0.73,0.44,sky==0)*cloudInk);
        if sky==5 && boltPower>0. {
            let local=uv;
            air+=vec3f(0.68,0.80,1.)*boltPower*flashStroke(local,floor((t+7.)/9.));
        }
        air+=(hash(v.pos.xy)-0.5)*0.017;
        c=mix(c,air,open);
    }
    if river {
        // Ripples refract a reflected view of the actual ridges and roof lines.
        let flow=vec2f(pos.x*21.-travel*0.086,pos.y*264.-waveTime*0.93);
        let wave=noise(flow)+0.53*noise(flow*2.51+vec2f(t,0.))-0.76;
        let shimmer=noise(flow*vec2f(0.82,3.12)+vec2f(0.,1.1*t));
        let amplitude=(0.003+0.085*max(0.,uv.y-0.704))*(0.44+2.40*force);
        let shift=pos.x+wave*amplitude*1.6;
        let image=pixel(vec2f(shift,min(0.703,0.704-(pos.y-0.704)*1.04+wave*amplitude)));
        let reflected=image.rgb*watercolor*cool+glow*(1.-image.a)*0.67;
        let beam=exp(-abs(shift+wave*0.115-mix(sunPos.x,moonPos.x,night))*23.);
        let reflection=mix(sun,moonlight,night)*visible*(sunFade+night*0.67);
        var water=mix(reflected,glow,0.32+wave*0.12)*(0.83-0.34*smoothstep(0.69,0.88,uv.y));
        water+=reflection*beam*(0.11+1.09*smoothstep(0.54,0.97,shimmer));
        foam+=smoothstep(0.47,0.95,force)*smoothstep(0.47,0.73,wave)*0.66;
        water+=foam*vec3f(0.7,0.85,0.96)+(0.025+0.12*force)*wave;
        let shoreline=pixel(vec2f(uv.x,0.700)).rgb*watercolor*cool;
        c=mix(mix(shoreline,water,smoothstep(0.704,0.712,uv.y)),c,base.a);
    }
    c+=boltPower*vec3f(0.19,0.24,0.34)*(0.24+0.76*open);
    // Preserve the disk while shading the areas under the calligraphy.
    let cutout=smoothstep(0.052,0.127,length((uv-sunPos)*vec2f(aspect,1.)));
    let relief=visible*sunFade*(1.-cutout)*smoothstep(0.082,0.156,uv.y);
    if p.ui.z>0.5 {
        let border=smoothstep(0.767,0.89,uv.y+0.009*fibers);
        let pigment=vec3f(0.23,0.525,0.47);
        let misty=mix(pigment,porcelain,smoothstep(0.05,0.74,lum));
        c=mix(c,misty,0.25*(1.-open)*(1.-saturated)*(1.-smoothstep(0.69,0.80,uv.y)));
        c+=vec3f(0.052,0.077,0.071)*(1.-light)+vec3f(0.06,0.055,0.035)*light;
        c=mix(c,porcelain,foreground*border*0.85);
    }else{
        c*=1.-shade*(0.7-0.14*smoothstep(0.15,0.24,uv.y))*(1.-relief);
        c*=1.-foreground*smoothstep(0.79,0.9,uv.y)*0.6;
    }
    }
    let margin=1.-foreground*max(upper,smoothstep(0.76,0.9,uv.y))*0.87;
    let haze=p.horizon.w;
    if haze>0. {
        let depth=1.-smoothstep(0.38,0.88,uv.y);
        var vapor=mix(vec3f(0.49,0.6,0.66),vec3f(0.94,0.97,0.98),light);
        if code==502 {vapor=vec3f(0.75,0.68,0.54)*(0.6+0.4*light);}
        if dusty {
            vapor=mix(vec3f(0.95,0.77,0.49),vec3f(0.78,0.44,0.16),force)*(0.63+0.37*light);
            let dustPos=(st-vec2f(travel*6.,waveTime*2.))*vec2f(0.074,0.24);
            let dust=hash(floor(dustPos));
            let fleck=length(fract(dustPos)-0.5);
            vapor+=smoothstep(0.86,1.,dust)*(1.-smoothstep(0.05,0.48,fleck))*0.45;
            vapor+=0.16*(noise(dustPos*0.075)-0.5);
        }
        let bank=noise(uv*vec2f(3.,17.)-vec2f(travel*0.012,waveTime*0.14));
        let depthFog=0.23+0.48*depth+0.46*bank+0.13*field;
        let curtain=select(depthFog,0.76+depth*0.44,code==502);
        c=mix(c,vapor,min(0.93,haze*curtain)*margin);
    }
    if code==900 {
        c+=vec3f(0.16,0.066,-0.042)*light*margin*(0.8+0.2*field);
    }
    if code==313 || code==901 {
        let border=1.-smoothstep(0.,0.07+0.09*field,min(min(uv.x,1.-uv.x),1.-uv.y));
        let iceDust=noise(st*0.72)+0.50*noise(st*1.42)+0.32*noise(st*2.78)-0.91;
        let ice=vec3f(0.78,0.91,1.)*(0.93+0.23*iceDust+0.13*field);
        c=mix(c,ice,(0.08+0.61*border)*margin);
    }
    let tint=select(select(vec3f(0.73,0.87,0.32),vec3f(1.,0.47,0.14),season==3),vec3f(1.,0.64,0.71),season==1);
    if !snow && !dusty && (season==1 || season==3) {
        let distant=foliage(st,t,0.,season==3,rain);
        let close=foliage(st,t,1.,season==3,rain);
        c=mix(c,distant.rgb,margin*distant.a);
        c=mix(c,close.rgb,margin*close.a);
    }
    if season==2 && light<0.68 && !rain && !snow && !dusty && force<0.55 {
        let tile=(st-vec2f(travel*1.5,-3.*t))/vec2f(61.,51.);
        let n=hash(floor(tile));
        let d=fract(tile)*vec2f(61.,51.)-vec2f(17.+26.*n+8.*sin(t+n*15.),13.+21.*hash(floor(tile)+3.));
        c+=vec3f(0.77,1.,0.41)*(0.5+0.5*sin(n*23.+t*1.7))*exp(-0.16*dot(d,d))*smoothstep(0.4,0.68,uv.y)*margin;
    }
    if rain || snow {
        let hail=code==304;
        let soft=weather(st,t,wind,snow,amount,hail);
        let fine=weather(st*1.82+21.,t*1.23,wind,snow && !rain,amount,false);
        let drops=(soft+fine*select(0.52,0.99,hail||code==404))*margin;
        var color=select(vec3f(0.94,0.965,1.),vec3f(0.61,0.87,1.),code==313);
        if sumi && p.ui.z>0.5 {
            color=select(vec3f(0.25,0.32,0.36),vec3f(1.),snow);
            if snow {c*=1.-0.16*margin*soft;}
        }
        c=mix(c,color,min(1.,drops));
        if code==403 {
            let squall=noise(vec2f(uv.x*3.-travel*0.18,uv.y*46.-waveTime*2.));
            c=mix(c,color,0.38*margin*squall*(0.56+force));
        }
    }
    c=mix(c,select(vec3f(1.),tint,leaf && season!=4),sparks);
    let f=uv.x*255.;
    let k=u32(f);
    let h=mix(height(k),height(min(k+1u,255u)),fract(f));
    let depth=h+uv.y-1.;
    if h>0. {c=mix(c,mix(vec3f(0.99,1.,1.),vec3f(0.58,0.77,0.95),smoothstep(0.002,0.046,depth)+0.04*hash(v.pos.xy)),smoothstep(-0.0006,0.0006,depth));}
    return vec4f(pow(clamp(c,vec3f(0.),vec3f(1.)),vec3f(2.2)),1.);
}
