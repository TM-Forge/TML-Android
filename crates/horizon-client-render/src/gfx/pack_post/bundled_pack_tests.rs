//! The bundled `TML-Bliss-Light.zip` translates as shipped: every dimension's programs and
//! the vanilla cloud program it now carries. Translation (and naga validation) happens here,
//! so a broken bundled shader fails the test suite instead of a device.

#[test]
fn bundled_pack_translates_and_draws_the_vanilla_clouds() {
    let bytes = include_bytes!("../../../assets/TML-Bliss-Light.zip").to_vec();
    let pack = horizon_shaders::Pack::from_zip_bytes("TML-Bliss-Light.zip", bytes).unwrap();
    let mut macros = horizon_shaders::Macros::standard();
    let (properties, _) = horizon_shaders::read_properties(&pack, &mut macros);
    let inputs = horizon_shaders::GameInputs {
        clouds: Some(crate::gfx::pack_entities::cloud_inputs()),
        ..Default::default()
    };
    for folder in ["", "world-1", "world1"] {
        let post = horizon_shaders::load_post(&pack, folder, &properties, &macros, &inputs);
        let errors: Vec<&String> = post
            .notes
            .iter()
            .filter(|n| n.contains("error") || n.contains("Error"))
            .collect();
        assert!(errors.is_empty(), "{folder}: {errors:?}");
    }
    // The pack draws the game's cloud mesh itself now, with a vanilla-style program: the
    // engine's own cloud draw then steps aside instead of drawing them twice.
    let post = horizon_shaders::load_post(&pack, "", &properties, &macros, &inputs);
    assert!(post.clouds.is_some(), "{:?}", post.notes);
    assert!(!post.clouds_off);
}

/// The dynamic-light snippet the game appends to terrain's vertex body (`pack_dynamic_light`)
/// compiles inside the bundled pack's own terrain program, uniforms and all.
#[test]
fn bundled_terrain_takes_the_dynamic_light_snippet() {
    let bytes = include_bytes!("../../../assets/TML-Bliss-Light.zip").to_vec();
    let pack = horizon_shaders::Pack::from_zip_bytes("TML-Bliss-Light.zip", bytes).unwrap();
    let mut macros = horizon_shaders::Macros::standard();
    let (properties, _) = horizon_shaders::read_properties(&pack, &mut macros);
    let dynamic = crate::gfx::pack_dynamic_light::declarations()
        + "layout(location = 0) in vec3 hz_p;\n";
    let body = String::from(
        "    hz_Vertex = vec4(hz_p, 1.0);\n    hz_Color = vec4(1.0);\n    \
         hz_Normal = vec3(0.0, 1.0, 0.0);\n    hz_MultiTexCoord0 = vec4(0.0);\n    \
         hz_MultiTexCoord1 = vec4(240.0);\n    hz_MultiTexCoord2 = vec4(240.0);\n",
    ) + &crate::gfx::pack_dynamic_light::body();
    let inputs = horizon_shaders::GameInputs {
        terrain: Some(horizon_shaders::GbuffersInputs {
            declarations: dynamic,
            body,
            ..Default::default()
        }),
        ..Default::default()
    };
    let post = horizon_shaders::load_post(&pack, "", &properties, &macros, &inputs);
    let errors: Vec<&String> = post
        .notes
        .iter()
        .filter(|n| n.contains("error") || n.contains("Error"))
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    assert!(post.terrain.is_some(), "{:?}", post.notes);
}