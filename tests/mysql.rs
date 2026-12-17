//! These tests require the configured local XAMPP database. Writes are rolled back.
use archive::{contact::Inquiry, database};
use std::time::{SystemTime, UNIX_EPOCH};

fn inquiry() -> Inquiry {
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    Inquiry {
        name: "O'Connor – परीक्षण".into(),
        email: format!("local-check-{id}@example.invalid"),
        message: "Rust & PHP <sample> 🦀".into(),
        consent: true,
    }
}

#[tokio::test]
#[ignore = "requires XAMPP"]
async fn app_account_cannot_read_inbox() {
    let pool = database::connect().await.unwrap();
    let result = sqlx::query("SELECT id FROM inquiries LIMIT 0")
        .execute(&pool)
        .await
        .unwrap_err();
    let error = result.as_database_error().unwrap();
    assert_eq!(error.code().as_deref(), Some("42000"));
    assert!(error.message().contains("denied"));
}

#[tokio::test]
#[ignore = "requires XAMPP"]
async fn procedure_blocks_duplicates_and_rolls_back() {
    let pool = database::connect().await.unwrap();
    let mut data = inquiry();
    for _ in 0..2 {
        let mut tx = pool.begin().await.unwrap();
        assert_eq!(database::write(&mut tx, &data).await.unwrap(), 1);
        data.email.make_ascii_uppercase();
        assert_eq!(database::write(&mut tx, &data).await.unwrap(), 0);
        tx.rollback().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "requires XAMPP"]
async fn three_per_sender_in_ten_minutes() {
    let pool = database::connect().await.unwrap();
    let mut data = inquiry();
    let mut tx = pool.begin().await.unwrap();
    for result in [1, 1, 1, 0] {
        data.message.push('X');
        assert_eq!(database::write(&mut tx, &data).await.unwrap(), result);
    }
    let other = inquiry();
    assert_eq!(database::write(&mut tx, &other).await.unwrap(), 1);
    tx.rollback().await.unwrap();
}

#[tokio::test]
#[ignore = "requires XAMPP"]
async fn concurrent_submissions_share_transaction_guard() {
    let pool = database::connect().await.unwrap();
    let data = inquiry();
    let mut first = pool.begin().await.unwrap();
    let mut second = pool.begin().await.unwrap();
    assert_eq!(database::write(&mut first, &data).await.unwrap(), 1);
    {
        let waiting = database::write(&mut second, &data);
        tokio::pin!(waiting);
        // A second writer must not pass the quota check before the first finishes.
        assert!(
            tokio::time::timeout(std::time::Duration::from_millis(100), &mut waiting)
                .await
                .is_err()
        );
        first.rollback().await.unwrap();
        assert_eq!(waiting.await.unwrap(), 1);
    }
    second.rollback().await.unwrap();
}

#[tokio::test]
#[ignore = "requires XAMPP"]
async fn global_submission_ceiling_applies_across_addresses() {
    let pool = database::connect().await.unwrap();
    let mut transaction = pool.begin().await.unwrap();
    let mut accepted = 0;
    for n in 0..61 {
        let mut record = inquiry();
        record.email = format!("qa-{n}-{}", record.email);
        accepted += database::write(&mut transaction, &record).await.unwrap();
    }
    transaction.rollback().await.unwrap();
    // An existing inquiry in the last minute can also consume a slot.
    assert!(accepted <= 60);
}
