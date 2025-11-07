use asset_overlay::FileProvider;
use modutils::Module;
use std::io::Cursor;

pub static CUSTOM_THIRD_PERSON_JSON: &str = r#"{"format_version":"1.18.10","minecraft:camera_entity":{"description":{"identifier":"minecraft:third_person"},"components":{"minecraft:camera":{"field_of_view":66.0,"near_clipping_plane":0.025,"far_clipping_plane":2500.0},"minecraft:camera_third_person":{},"minecraft:camera_render_player_model":{},"minecraft:camera_attach_to_player":{},"minecraft:camera_offset":{"view":[0.0,0.0],"entity":[0.0,2.0,5.0]},"minecraft:camera_look_at_player":{},"minecraft:camera_orbit":{"azimuth_smoothing_spring":0,"polar_angle_smoothing_spring":0,"distance_smoothing_spring":0,"polar_angle_min":0.1,"polar_angle_max":179.9,"radius":4.0},"minecraft:camera_avoidance":{"relax_distance_smoothing_spring":0.0,"distance_constraint_min":0.25},"minecraft:camera_perspective_option":{"view_mode":"third_person"},"minecraft:update_player_from_camera":{"look_mode":"along_camera"},"minecraft:camera_player_sleep_vignette":{},"minecraft:gameplay_affects_fov":{},"minecraft:allow_inside_block":{},"minecraft:extend_player_rendering":{}}}}"#;
pub static CUSTOM_THIRD_PERSON_FRONT_JSON: &str = r#"{"format_version":"1.18.10","minecraft:camera_entity":{"description":{"identifier":"minecraft:third_person_front"},"components":{"minecraft:camera":{"field_of_view":66.0,"near_clipping_plane":0.025,"far_clipping_plane":2500.0},"minecraft:camera_third_person":{},"minecraft:camera_render_player_model":{},"minecraft:camera_attach_to_player":{},"minecraft:camera_offset":{"view":[0.0,0.0],"entity":[0.0,2.0,5.0]},"minecraft:camera_look_at_player":{},"minecraft:camera_orbit":{"azimuth_smoothing_spring":0,"polar_angle_smoothing_spring":0,"distance_smoothing_spring":0,"polar_angle_min":0.1,"polar_angle_max":179.9,"radius":4.0,"invert_x_input":true},"minecraft:camera_avoidance":{"relax_distance_smoothing_spring":0.0,"distance_constraint_min":0.25},"minecraft:camera_perspective_option":{"view_mode":"third_person_front"},"minecraft:update_player_from_camera":{"look_mode":"at_camera"},"minecraft:camera_player_sleep_vignette":{},"minecraft:gameplay_affects_fov":{},"minecraft:allow_inside_block":{},"minecraft:extend_player_rendering":{}}}}"#;
pub static CUSTOM_FIRST_PERSON_JSON: &str = r#"{"format_version":"1.18.10","minecraft:camera_entity":{"description":{"identifier":"minecraft:first_person"},"components":{"minecraft:camera":{"field_of_view":66.0,"near_clipping_plane":0.025,"far_clipping_plane":2500.0},"minecraft:camera_first_person":{},"minecraft:camera_render_first_person_objects":{},"minecraft:camera_attach_to_player":{},"minecraft:camera_offset":{"view":[0.0,0.0],"entity":[0.0,0.0,0.0]},"minecraft:camera_direct_look":{"pitch_min":-89.9,"pitch_max":89.9},"minecraft:camera_perspective_option":{"view_mode":"first_person"},"minecraft:update_player_from_camera":{"look_mode":"along_camera"},"minecraft:extend_player_rendering":{},"minecraft:camera_player_sleep_vignette":{},"minecraft:vr_comfort_move":{},"minecraft:default_input_camera":{},"minecraft:gameplay_affects_fov":{},"minecraft:allow_inside_block":{}}}}"#;
#[ctor::ctor]
fn main() {
    let mut lib = Module::find("libminecraftpe".to_string());
    asset_overlay::hook_aaset(&mut lib);
    asset_overlay::register_provider(Box::new(FileOverwrite {}));
}
struct FileOverwrite {}
impl FileProvider for FileOverwrite {
    fn get_file(
        &mut self,
        name: &std::path::Path,
        asset: &ndk::asset::AssetManager,
    ) -> Option<Box<asset_overlay::SyncFile>> {
        let path_str = name.as_os_str().as_encoded_bytes();
        let camera_config = if path_str
            .ends_with(b"resource_packs/vanilla/cameras/first_person.json")
        {
            CUSTOM_FIRST_PERSON_JSON
        } else if path_str.ends_with(b"resource_packs/vanilla/cameras/third_person.json") {
            CUSTOM_THIRD_PERSON_JSON
        } else if path_str.ends_with(b"resource_packs/vanilla/cameras/third_person_front.json") {
            CUSTOM_THIRD_PERSON_FRONT_JSON
        } else {
            return None;
        };
        return Some(Box::new(Cursor::new(camera_config)));
    }
}
