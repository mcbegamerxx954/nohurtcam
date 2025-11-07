use asset_overlay::FileProvider;
use modutils::Module;
use std::io::Cursor;

pub static CUSTOM_THIRD_PERSON_JSON: &str = include_str!("../assets/third_person.json");
pub static CUSTOM_THIRD_PERSON_FRONT_JSON: &str = include_str!("../assets/third_person_front.json");
pub static CUSTOM_FIRST_PERSON_JSON: &str = include_str!("../assets/first_person.json");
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
