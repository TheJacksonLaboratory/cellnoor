use axum::{Json, extract::State};
use cellnoor_types::app_feedback::NewAppFeedback;

use crate::{
    auth::AuthUser,
    db::{self, DbError, FieldValues, Insert},
    state::AppState,
};

pub async fn create_app_feedback(
    State(state): State<AppState>,
    user: AuthUser,
    crate::extract::JsonExtractor(feedback): crate::extract::JsonExtractor<NewAppFeedback>,
) -> Result<Json<()>, DbError> {
    state
        .in_transaction(user, async |tx| insert_app_feedback(tx, &feedback).await)
        .await
}

pub(crate) async fn insert_app_feedback(
    tx: &db::Transaction<'_>,
    new_record: &NewAppFeedback,
) -> Result<(), DbError> {
    tx.insert(new_record).await
}

impl Insert for NewAppFeedback {
    type Field = &'static str;

    fn fields(&self) -> FieldValues<'_, Self::Field> {
        let Self { feedback } = self;

        vec![("feedback", feedback)]
    }
}

#[cfg(test)]
pub(crate) async fn insert_test_app_feedback(
    tx: &db::Transaction<'_>,
) -> Result<cellnoor_types::app_feedback::AppFeedbackDetailed, DbError> {
    use crate::handlers::app_feedback::index::select_app_feedback;

    let new = NewAppFeedback {
        feedback: crate::db::dummy_data::random_name_for("app_feedback").into(),
    };

    insert_app_feedback(tx, &new).await?;

    // The insert is visible to `select_app_feedback` only if `tx`'s user is
    // staff
    let inserted = select_app_feedback(tx)
        .await?
        .into_iter()
        .find(|f| f.feedback.feedback == new.feedback)
        .ok_or(DbError::ResourceNotFound)?;

    Ok(inserted)
}

#[cfg(test)]
pub(crate) mod test {
    use super::insert_test_app_feedback;
    use crate::state::dev_util::db_client_as_admin;

    #[tokio::test(flavor = "multi_thread")]
    async fn insert() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        insert_test_app_feedback(&tx).await.unwrap();
    }
}
