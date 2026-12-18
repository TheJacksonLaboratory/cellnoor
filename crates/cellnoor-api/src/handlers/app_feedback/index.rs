use axum::{Json, extract::State};
use cellnoor_types::app_feedback::AppFeedbackDetailed;

use crate::{
    auth::AuthUser,
    db::{self, DbError, Sql},
    state::AppState,
};

pub async fn index_app_feedback(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<Vec<AppFeedbackDetailed>>, DbError> {
    state.in_transaction(user, select_app_feedback).await
}

pub(in super::super) async fn select_app_feedback(
    tx: &db::Transaction<'_>,
) -> Result<Vec<AppFeedbackDetailed>, DbError> {
    static SELECT_APP_FEEDBACK: &str = "select app_feedback_detailed from app_feedback_detailed \
                                        order by (app_feedback).created_at desc";

    tx.query_into(&Sql::new(SELECT_APP_FEEDBACK, Vec::new()))
        .await
}

#[cfg(test)]
mod test {
    use pretty_assertions::assert_eq;

    use crate::{
        auth::AuthUser,
        handlers::app_feedback::{create::insert_test_app_feedback, index::select_app_feedback},
        state::dev_util::db_client_as_admin,
    };

    #[tokio::test(flavor = "multi_thread")]
    async fn select() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        let inserted = insert_test_app_feedback(&tx).await.unwrap();

        let selected = select_app_feedback(&tx).await.unwrap();

        assert!(selected.contains(&inserted));
        assert_eq!(inserted.creator.id, AuthUser::dev_admin().id());
    }
}
