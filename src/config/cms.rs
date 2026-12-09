use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Cms {
    #[env("CMS_MENU_MAX_DEPTH", default = 16)]
    pub menu_max_depth: i32,
}

impl Cms {
    pub fn menu_depth(&self) -> i32 {
        self.menu_max_depth.clamp(1, 64)
    }
}
