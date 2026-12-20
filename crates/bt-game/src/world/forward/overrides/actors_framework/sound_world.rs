use crate::world::World;
use bt_audio::sfx::ReleasePolicy;
use bt_audio::sfx::SourceId;

/// `func_800C330C`. Rule: i32 to u8 as C converts (`as`); ReleasePolicy wraps u8.
pub(in crate::world) fn set_source_release_policy(
    world: &mut World,
    source: SourceId,
    policy: i32,
) {
    world
        .audio
        .sources
        .set_policy(source, ReleasePolicy(policy as u8));
}
