#[cfg(test)]
mod test {
    use cellnoor_types::app_feedback::NewAppFeedback;

    use crate::{
        handlers::app_feedback::create::insert_test_app_feedback,
        state::dev_util::db_client_as_admin,
    };

    #[tokio::test(flavor = "multi_thread")]
    async fn delete() {
        let mut client = db_client_as_admin().await;
        let tx = client.begin().await.unwrap();

        let feedback = insert_test_app_feedback(&tx).await.unwrap();

        tx.delete::<NewAppFeedback>(feedback.feedback.id)
            .await
            .unwrap();
    }
}
