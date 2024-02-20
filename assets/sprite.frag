#version 330
precision mediump float;

in vec2 uv;
in vec2 pos_out;

out vec4 color;

uniform sampler2D chars_sampler;
uniform sampler1D syspallete_sampler;
uniform sampler1D palletes_sampler;
uniform float pallette_offset;

void main() {
	float color_id = texture(chars_sampler, uv).r * 256.0;
	color_id += pallette_offset * 4;
	color_id /= 31.0;
	float plcolor_id = texture(palletes_sampler, color_id).r * 256 / 64;
	color = texture(syspallete_sampler, plcolor_id);
}
