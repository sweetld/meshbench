struct Brush {
    origin: vec4<f32>, direction: vec4<f32>,
    reflected: vec4<f32>, reflected_normal: vec4<f32>,
    settings: vec4<f32>,
}
@group(0) @binding(0) var<uniform> brush: Brush;
@group(0) @binding(1) var<storage,read_write> points: array<f32>;
@group(0) @binding(2) var<storage,read> aux: array<f32>;

fn dab(p:vec3<f32>, origin:vec3<f32>, n:vec3<f32>, normal:vec3<f32>, avg:vec3<f32>)->vec4<f32>{
    let d=origin-p;
    let r=brush.origin.w;
    if dot(d,d)>=r*r || (brush.settings.y>0. && dot(normal,n)<=0.) {return vec4<f32>(0.);}
    let t=clamp((1.-length(d)/r)/max(0.01,1.-brush.reflected.w),0.,1.);
    let w=t*t*(3.-2.*t);
    let tangent=d-n*dot(n,d);
    var motion=n*r*0.16;
    switch u32(brush.settings.x) {
        case 1u: {motion=normal*r*0.16;}
        case 2u: {motion=avg-p;}
        case 3u: {motion=n*dot(n,d);}
        case 4u: {motion=tangent*0.55;}
        case 5u: {motion=tangent*0.38-n*(r*0.09*w);}
        default: {}
    }
    return vec4<f32>(motion*w,w);
}
@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) gid:vec3<u32>){
    let i=gid.x;
    if i>=u32(brush.settings.z){return;}
    let k=i*3u;
    let p=vec3<f32>(points[k],points[k+1u],points[k+2u]);
    var normal=vec3<f32>(0.);
    var avg=vec3<f32>(0.);
    if brush.settings.x==1. || brush.settings.y>0. {normal=vec3<f32>(aux[k],aux[k+1u],aux[k+2u]);}
    if brush.settings.x==2. {
        let j=k+u32(brush.settings.w);
        avg=vec3<f32>(aux[j],aux[j+1u],aux[j+2u]);
    }
    let a=dab(p,brush.origin.xyz,brush.direction.xyz,normal,avg);
    var motion=a.xyz;
    if brush.reflected_normal.w>0. {
        let b=dab(p,brush.reflected.xyz,brush.reflected_normal.xyz,normal,avg);
        if b.w>0. {motion=(motion+b.xyz)*(max(a.w,b.w)/(a.w+b.w));}
    }
    let q=p+motion*brush.direction.w;
    points[k]=q.x;
    points[k+1u]=q.y;
    points[k+2u]=q.z;
}
