fn main() {
    if cfg!(debug_assertions) {
        let app_id = option_env!("APP_ID").unwrap_or_default();
        let app_jwe_secret = option_env!("APP_JWE_SECRET").unwrap_or_default();
        let app_jwt_secret = option_env!("APP_JWT_SECRET").unwrap_or_default();

        println!("cargo:rustc-env=APP_ID={app_id}");
        println!("cargo:rustc-env=APP_JWE_SECRET={app_jwe_secret}");
        println!("cargo:rustc-env=APP_JWT_SECRET={app_jwt_secret}");
    }

    cynic_codegen::register_schema("schema")
        .from_sdl_file("schema.graphql")
        .expect("Could not read schema.graphql")
        .as_default()
        .expect("Could not set schema as default");
}
