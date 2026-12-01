use std::any::{Any, TypeId};

use crate::{Diagnostic, Family, SourceFile, SourceSpan};

pub trait Frontend {
    fn analyze(&self, source: &SourceFile) -> Result<Vec<Block>, Diagnostic>;
}

/// An analyzed source block with a model that can be queried by its family type.
pub struct Block {
    family_key: &'static str,
    family_type: TypeId,
    source: SourceSpan,
    model: Box<dyn Any>,
}

impl Block {
    pub fn new<F: Family>(source: SourceSpan, model: F::Model) -> Self {
        Self {
            family_key: F::KEY,
            family_type: TypeId::of::<F>(),
            source,
            model: Box::new(model),
        }
    }

    pub fn family_key(&self) -> &'static str {
        self.family_key
    }

    pub fn family_type(&self) -> TypeId {
        self.family_type
    }

    pub fn source(&self) -> &SourceSpan {
        &self.source
    }

    pub fn model<F: Family>(&self) -> Option<&F::Model> {
        if self.family_type == TypeId::of::<F>() {
            self.model.downcast_ref()
        } else {
            None
        }
    }
}
