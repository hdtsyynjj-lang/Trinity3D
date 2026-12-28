//! WGSL-шейдер Trinity3D: 3D-освещение + процедурные индустриальные плиты.

pub const BASIC_SHADER: &str = r#"
struct CameraUniform {
    view_proj: mat4x4<f32>,
};

@group(0) @binding(0)
var<uniform> camera: CameraUniform;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
    @location(3) uv: vec2<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) world_pos: vec3<f32>,
};

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = camera.view_proj * vec4<f32>(in.position, 1.0);
    out.normal = in.normal;
    out.color = in.color;
    out.uv = in.uv;
    out.world_pos = in.position;
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let n = normalize(in.normal);
    let light_dir = normalize(vec3<f32>(0.45, 0.85, 0.35));
    let diff = max(dot(n, light_dir), 0.0);
    let ambient = 0.28;

    // Процедурные швы плит (индустриальный стиль Quake 2)
    let gx = abs(fract(in.uv.x) - 0.5);
    let gy = abs(fract(in.uv.y) - 0.5);
    let seam = select(1.0, 0.65, gx > 0.46 || gy > 0.46);

    // Лёгкий атмосферный туман
    let dist = length(in.world_pos);
    let fog = clamp((dist - 15.0) / 55.0, 0.0, 0.65);
    let fog_color = vec3<f32>(0.06, 0.06, 0.08);

    let lit = in.color * seam * (ambient + diff * 0.82);
    let final_color = mix(lit, fog_color, fog);
    return vec4<f32>(final_color, 1.0);
}
"#;
