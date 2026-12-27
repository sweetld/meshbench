struct Camera { vp: mat4x4<f32>, eye: vec4<f32>, at: vec4<f32> }
@group(0) @binding(0) var<uniform> cam: Camera;
struct V {
 @builtin(position) pos: vec4<f32>,
 @location(0) normal: vec3<f32>,
 @location(1) colour: vec3<f32>,
 @location(2) bary: vec3<f32>
}
@vertex fn vs(@location(0) p:vec3<f32>,@location(1) n:vec3<f32>,@location(2) c:vec3<f32>,@builtin(vertex_index) id:u32)->V{
 var v:V;
 v.pos=cam.vp*vec4<f32>(p,1.);
 v.normal=n;v.colour=c;v.bary=vec3<f32>(0.);v.bary[id%3u]=1.;
 return v;
}
@fragment fn fs(v:V,@builtin(front_facing) front:bool)->@location(0) vec4<f32>{
 let n=normalize(select(-v.normal,v.normal,front));
 let eye=cam.eye.xyz;
 let key=normalize(eye*0.65+vec3<f32>(-0.8,-0.35,1.1));
 let diff=max(0.,dot(n,key));
 let spec=pow(max(0.,dot(normalize(key+eye),n)),35.)*0.24;
 let rim=pow(1.-abs(dot(n,eye)),3.)*0.14;
 let base=v.colour*(0.44+0.52*diff+0.12*n.z+0.09*max(0.,dot(n,eye)))+spec+rim;
 let edges=smoothstep(vec3<f32>(0.),fwidth(v.bary)*0.95,v.bary);
 let f=select(1.,min(min(edges.x,edges.y),edges.z),cam.eye.w>0.);
 return vec4<f32>(mix(vec3<f32>(0.12,0.18,0.22),base,f),1.);
}
