//! TML Extras' dynamic lights for packs (`dynamic_light.rs`): the compatibility lightmap
//! coordinate `gl_MultiTexCoord1.x` (block light in 16ths) is raised to the brightest source
//! within reach, one level per block, as `terrain.wgsl` and `entity.wgsl` do for the native
//! renderer. Packs then sample their own lightmap and no light is missing under a shader pack.
//!
//! The game provides `horizonDynamicLightCount` and `horizonDynamicLight0`..`15` as
//! camera-relative `[x, y, z, level]` (nearest first, zeros past the count); the declarations
//! below make the translator put them in the program's uniform block, and [`BODY`] is appended
//! to a gbuffers vertex body after `hz_Vertex` and `hz_MultiTexCoord1` are set. Off, the count
//! is 0 and the vertex is unchanged.

use crate::dynamic_light;

/// The program's declarations: how many sources, then each one's position and level.
pub fn declarations() -> String {
    let mut out = String::from("uniform int horizonDynamicLightCount;\n");
    for k in 0..dynamic_light::MAX {
        out.push_str(&format!("uniform vec4 horizonDynamicLight{k};\n"));
    }
    out
}

/// The vertex statements: raise `hz_MultiTexCoord1.x` (block light, 16 per level) to the
/// brightest source's level minus its distance, in 16ths as `dynamic_block_light` does.
pub fn body() -> String {
    let mut out = String::from(
        "    {\n        float hz_dl = 0.0;\n        vec3 hz_dl_pos = hz_Vertex.xyz;\n",
    );
    for k in 0..dynamic_light::MAX {
        let prefix = if k == 0 {
            String::from("if (horizonDynamicLightCount > 0) ")
        } else {
            format!("else if (horizonDynamicLightCount > {k}) ")
        };
        out.push_str(&format!(
            "        {prefix}{{ vec4 hz_l = horizonDynamicLight{k}; hz_dl = max(hz_dl, hz_l.w - distance(hz_dl_pos, hz_l.xyz)); }}\n",
        ));
    }
    out.push_str(
        "        hz_MultiTexCoord1.x = max(hz_MultiTexCoord1.x, hz_dl * 16.0);\n    }\n",
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every source has a uniform of its own and the body reads all of them; the first check is
    /// unconditional so a count of 1 still reads light 0.
    #[test]
    fn one_statement_per_light() {
        let d = declarations();
        let b = body();
        assert!(d.contains("uniform int horizonDynamicLightCount;"));
        assert!(b.contains("if (horizonDynamicLightCount > 0) { vec4 hz_l = horizonDynamicLight0;"));
        for k in 0..dynamic_light::MAX {
            assert!(d.contains(&format!("uniform vec4 horizonDynamicLight{k};")));
            assert!(b.contains(&format!("horizonDynamicLight{k};")));
        }
        assert!(b.ends_with("hz_MultiTexCoord1.x = max(hz_MultiTexCoord1.x, hz_dl * 16.0);\n    }\n"));
    }
}