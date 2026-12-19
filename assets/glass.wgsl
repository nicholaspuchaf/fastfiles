// Fundo procedural interno. A normal do vidro desvia os raios perto da borda.
@group(0) @binding(0) var<storage,read_write> pixels: array<u32>;

fn distance_to_edge(p: vec2f) -> f32 {
    let q = abs(p - vec2f(384.,192.)) - vec2f(376.,184.);
    return length(max(q,vec2f(0.))) + min(max(q.x,q.y),0.) - 8.;
}

@compute @workgroup_size(8,8)
fn main(@builtin(global_invocation_id) id:vec3u) {
    let p = vec2f(id.xy) + 0.5;
    let d = distance_to_edge(p);
    let rim = smoothstep(-12.,0.,d);
    let gradient = vec2f(distance_to_edge(p+vec2f(1.,0.)),distance_to_edge(p+vec2f(0.,1.))) - d;
    let normal = normalize(vec3f(gradient*rim,0.6));
    let ray = refract(vec3f(0.,0.,-1.),normal,1./1.48);
    let uv = (p + ray.xy*12.)/vec2f(768.,384.);
    let wave = uv.y + 0.26*sin(uv.x*4.+0.55);
    let ribbon = 1.-smoothstep(0.,0.38,abs(wave-0.18));
    let shine = 1.-smoothstep(0.,0.012,abs(wave-0.18));
    let light = max(0.,dot(normal.xy,vec2f(-0.56,-0.83)));
    let alpha = (0.045*ribbon*ribbon+0.042*shine+0.16*light*rim)*(1.-smoothstep(-1.,0.,d));
    pixels[id.y*768u+id.x]=pack4x8unorm(vec4f(1.,0.90,0.88,alpha));
}
