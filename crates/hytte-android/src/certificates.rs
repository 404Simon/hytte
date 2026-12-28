use jni::errors::ThrowRuntimeExAndDefault;
use jni::objects::JObject;
use jni::{EnvUnowned, jni_mangle};
use rustls_platform_verifier::android::init_with_env;

#[jni_mangle("com.hytte.app.Certificates")]
pub fn check_with_system<'local>(
    mut env: EnvUnowned<'local>,
    _: JObject<'local>,
    context: JObject<'local>,
) {
    env.with_env(|env| init_with_env(env, context))
        .resolve::<ThrowRuntimeExAndDefault>();
}
