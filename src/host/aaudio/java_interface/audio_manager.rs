use jni::refs::Reference as _;

use super::{
    utils::{
        get_context, get_property, get_system_property, get_system_service, with_attached, Env,
        JObject, JResult,
    },
    AudioManager, Context,
};

impl AudioManager {
    /// Get the AAudio mixer burst count from system property
    pub fn get_mixer_bursts() -> Result<i32, String> {
        let context = get_context();

        with_attached(context, |env, _context| get_mixer_bursts(env))
            .map_err(|error| error.to_string())
    }

    /// The sample rate the device's primary output runs at, the rate an output
    /// stream takes the low-latency path at (`PROPERTY_OUTPUT_SAMPLE_RATE`).
    pub fn get_output_sample_rate() -> Result<i32, String> {
        let context = get_context();

        with_attached(context, |env, context| {
            get_int_property(env, &context, AudioManager::PROPERTY_OUTPUT_SAMPLE_RATE)
        })
        .map_err(|error| error.to_string())
    }
}

fn get_mixer_bursts<'j>(env: &mut Env<'j>) -> JResult<i32> {
    let mixer_bursts = get_system_property(env, "aaudio.mixer_bursts", "2")?;

    let mixer_bursts_string = String::from(mixer_bursts.mutf8_chars(env)?);

    mixer_bursts_string
        .parse::<i32>()
        .map_err(|e| jni::errors::Error::ParseFailed(e.to_string()))
}

fn get_int_property<'j>(env: &mut Env<'j>, context: &JObject<'j>, name: &str) -> JResult<i32> {
    let audio_manager = get_system_service(env, context, Context::AUDIO_SERVICE)?;

    let value = get_property(env, &audio_manager, name)?;
    if value.is_null() {
        return Err(jni::errors::Error::ParseFailed(format!(
            "AudioManager states no {name}"
        )));
    }

    let value_string = String::from(value.mutf8_chars(env)?);

    value_string
        .parse::<i32>()
        .map_err(|e| jni::errors::Error::ParseFailed(e.to_string()))
}
