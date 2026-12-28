struct Camera { vp: mat4x4<f32>, eye: vec4<f32>, at: vec4<f32>, clip:vec4<f32> }
@group(0) @binding(0) var<uniform> cam: Camera;
struct V {
 @builtin(position) pos: vec4<f32>,
 @location(0) normal: vec3<f32>,
 @location(1) colour: vec3<f32>,
 @location(2) bary: vec3<f32>, @location(3) cut:f32,@location(4) @interpolate(flat) shadow:u32, @location(5) @interpolate(flat) boundary:u32
}
@vertex fn vs(@location(0) p:vec3<f32>,@location(1) n:vec3<f32>,@location(2) c:vec4<f32>,@builtin(vertex_index) id:u32,@builtin(instance_index) part:u32)->V{
 var v:V;
 v.shadow=part/2u;
 v.cut=select(1.,dot(cam.clip,vec4<f32>(p,1.)),part%2u==0u);
 let ground=vec3<f32>(p.xy+vec2<f32>(0.32,0.19)*max(0.,p.z),-0.025);
 v.pos=cam.vp*vec4<f32>(select(p,ground,v.shadow==1u),1.);
 v.normal=n;v.colour=c.xyz;v.boundary=u32(c.w);v.bary=vec3<f32>(0.);v.bary[id%3u]=1.;
 return v;
}
@fragment fn fs(v:V,@builtin(front_facing) front:bool)->@location(0) vec4<f32>{
 if(v.cut<0.){discard;}
 if(v.shadow==1u){return vec4<f32>(0.59,0.65,0.70,1.);}
 let n=normalize(select(-v.normal,v.normal,front));
 let eye=cam.eye.xyz;
 let key=normalize(eye*0.65+vec3<f32>(-0.8,-0.35,1.1));
 let diff=max(0.,dot(n,key));
 let spec=pow(max(0.,dot(normalize(key+eye),n)),mix(12.,78.,cam.at.w))*cam.at.w*0.42;
 let rim=pow(1.-abs(dot(n,eye)),3.)*0.14;
 let fill=max(0.,dot(n,normalize(vec3<f32>(1.,0.4,0.55))));
 let base=select(vec3<f32>(0.93,0.52,0.24),v.colour,front)*(0.37+0.54*diff+0.14*fill+0.08*n.z+0.10*max(0.,dot(n,eye)))+spec+rim;
 let edges=smoothstep(vec3<f32>(0.),fwidth(v.bary)*0.95,v.bary);
 let f=select(1.,min(min(edges.x,edges.y),edges.z),cam.eye.w>0.);
 let border=smoothstep(vec3<f32>(0.),fwidth(v.bary)*2.3,v.bary);
 let keep=select(vec3<f32>(1.),border,(vec3<u32>(v.boundary)&vec3<u32>(1u,2u,4u))!=vec3<u32>(0u));
 let shaded=mix(vec3<f32>(0.12,0.18,0.22),base,f);
 return vec4<f32>(mix(vec3<f32>(0.45,0.075,0.01),shaded,min(keep.x,min(keep.y,keep.z))),1.);
}
