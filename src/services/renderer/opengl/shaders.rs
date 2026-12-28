//! The programs that run on the graphics processor. They place and light a model
//! as `projection` and `triangle` do.

pub const VERTEX: &str = r#"#version 150 core
in vec3 position;
in vec2 uv;
in vec4 tint;
uniform mat3 turn;
uniform vec3 center;
uniform float scale;
uniform vec2 middle;
uniform float eye; // 0 without perspective
uniform vec2 size;
uniform float range;
out vec3 seen;
out vec2 at;
out vec4 color;
void main() {
    vec3 v = turn * (position - center) * scale;
    float w = eye > 0.0 ? 1.0 - v.z / eye : 1.0;
    seen = v;
    at = uv;
    color = tint;
    // The first row read back is the top of the view.
    gl_Position = vec4(
        (v.x + middle.x * w) / size.x * 2.0 - w,
        (middle.y * w - v.y) / size.y * 2.0 - w,
        -v.z / range,
        w);
}
"#;

pub const FRAGMENT: &str = r#"#version 150 core
in vec3 seen;
in vec2 at;
in vec4 color;
uniform bool line;
uniform int textured; // 0 not, 1 as pixels, 2 as packed blocks
uniform float eye;
uniform sampler2D image;
uniform usampler2D blocks;
uniform ivec2 extent; // of packed blocks, in pixels
uniform ivec2 wrap;   // of packed blocks: 0 clamp, 1 repeat, 2 mirrored
out vec4 result;
uniform vec3 light; // y down
uniform float strength;
uniform float ambient;
float wrapped(float v, int mode) {
    if (mode == 0) return clamp(v, 0.0, 1.0);
    if (mode == 1) return fract(v);
    return 1.0 - abs(mod(v, 2.0) - 1.0);
}
// As `Blocks::color` unpacks a pixel.
vec3 unpacked() {
    vec2 unit = vec2(wrapped(at.x, wrap.x), wrapped(at.y, wrap.y));
    ivec2 p = min(ivec2(unit * vec2(extent)), extent - 1);
    uvec3 block = texelFetch(blocks, p / 4, 0).rgb;
    int shift = (p.y % 4 * 4 + p.x % 4) * 3;
    uint low = (block.g >> 16) | (block.b << 16);
    uint step = (shift < 16 ? low >> shift : block.b >> (shift - 16)) & 7u;
    uvec3 first = uvec3(block.r, block.r >> 8, block.r >> 16) & 255u;
    uvec3 last = uvec3(block.r >> 24, block.g, block.g >> 8) & 255u;
    return vec3((first * (7u - step) + last * step + 3u) / 7u) / 255.0;
}
void main() {
    if (line) {
        result = color;
        return;
    }
    vec3 p = vec3(seen.x, -seen.y, seen.z);
    vec3 normal = normalize(cross(dFdx(p), dFdy(p)));
    // Both sides are lit: turn the normal to whoever looks.
    vec3 viewer = eye > 0.0 ? vec3(0.0, 0.0, eye) - p : vec3(0.0, 0.0, 1.0);
    if (dot(normal, viewer) < 0.0) normal = -normal;
    float shade = ambient + strength * max(dot(normal, light), 0.0);
    vec3 texel = textured == 0 ? vec3(1.0) : textured == 1 ? texture(image, at).rgb : unpacked();
    result = vec4(texel * color.rgb * shade, 1.0);
}
"#;
