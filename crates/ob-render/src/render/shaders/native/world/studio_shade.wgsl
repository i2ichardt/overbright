// Studio's shading modes (appended to the world module by `studio_shade_source`; never part of the game's text).
// The game's functions keep their bodies under the names world_colour_game / reflect_colour_game.
fn studio_colour(in: VertexOut, alpha_test: bool) -> vec4<f32> {
    let texel = sample_tex(in.uv);
    let a = texel.a * in.color.a;
    if alpha_test && a <= ALPHA_REF {
        discard;
    }
    var rgb = texel.rgb;
    if STUDIO_SHADE == 2u {
        rgb = vec3<f32>(0.62, 0.64, 0.66);
    } else if STUDIO_SHADE == 3u {
        rgb = clamp(in.color.rgb * 2.0, vec3<f32>(0.0), vec3<f32>(1.0));
    } else if STUDIO_SHADE == 4u {
        return vec4<f32>(0.72, 0.95, 0.35, 1.0);
    }
    return vec4<f32>(rgb, a);
}

fn world_colour(in: VertexOut, alpha_test: bool, fogged: bool) -> vec4<f32> {
    return studio_colour(in, alpha_test);
}

fn reflect_colour(in: VertexOut, alpha_test: bool) -> vec4<f32> {
    return studio_colour(in, alpha_test);
}
