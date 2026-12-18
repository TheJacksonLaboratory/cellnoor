use macro_attributes::{base_model, select};
use uuid::Uuid;

use crate::{Relation, person::SavedPersonRecord};

#[base_model]
pub struct NewAppFeedback {
    pub feedback: String,
}

impl Relation for NewAppFeedback {
    const NAME: &'static str = "app_feedback";
}

#[select]
#[cfg_attr(feature = "postgres-types", postgres(name = "app_feedback"))]
pub struct AppFeedback {
    pub id: Uuid,
    pub created_by: Uuid,
    pub created_at: jiff::Timestamp,
    pub feedback: String,
}

#[select]
#[cfg_attr(feature = "postgres-types", postgres(name = "app_feedback_detailed"))]
pub struct AppFeedbackDetailed {
    #[cfg_attr(feature = "serde", serde(flatten))]
    #[cfg_attr(feature = "postgres-types", postgres(name = "app_feedback"))]
    pub feedback: AppFeedback,
    pub creator: SavedPersonRecord,
}
