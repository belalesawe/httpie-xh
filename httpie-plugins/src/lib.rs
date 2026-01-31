// Plugin system placeholder
// In a full implementation, this would contain traits for auth plugins
// and other extensibility mechanisms

pub trait AuthPlugin {
    fn name(&self) -> &str;
    fn apply(&self, request: &mut reqwest::blocking::Request);
}
