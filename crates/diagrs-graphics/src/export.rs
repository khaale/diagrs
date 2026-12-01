use crate::Scene;

pub trait Exporter {
    fn export(&self, scene: &Scene) -> Artifact;
}

pub struct Artifact {
    pub media_type: String,
    pub bytes: Vec<u8>,
}
