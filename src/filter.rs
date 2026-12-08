use chrono::{DateTime, Local, TimeDelta};
use rayon::prelude::*;
use serde_json::Value;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;
use tracing::info;

pub fn filter_identities_by_status(identities: Vec<Value>, status: &str) -> Vec<Value> {
    info!(
        "Filtering {} identities by Status: {} ...",
        identities.len(),
        status
    );
    let filtered_identities: Vec<Value> = identities
        .par_iter()
        .filter(|identity| identity.get("status").unwrap_or_default().eq(status))
        .cloned()
        .collect();

    info!(
        "{} identities remaining after filtering by Status: {}",
        filtered_identities.len(),
        status
    );
    filtered_identities
}

pub fn filter_identities_by_lastmodified_older_than(
    identities: Vec<Value>,
    inactive_days: i64,
) -> Vec<Value> {
    info!(
        "Filtering {} identities by lastModificationDateUtc older than {} days ...",
        identities.len(),
        inactive_days
    );

    let now = chrono::Utc::now();

    let identities: Vec<Value> = identities
        .par_iter()
        .filter(|identity| {
            let lastmodified = identity
                .get("lastModificationDateUtc")
                .unwrap_or_default()
                .as_str()
                .unwrap();
            let lastmodifier_datetime =
                DateTime::parse_from_rfc3339(lastmodified).unwrap().to_utc();
            let timediff = now - lastmodifier_datetime;
            dbg!(&timediff);
            dbg!(TimeDelta::days(inactive_days));
            timediff > TimeDelta::days(inactive_days)
        })
        .cloned()
        .collect();

    info!(
        "{} identities remaining last modified more than {} days ago",
        identities.len(),
        inactive_days
    );
    identities
}

pub async fn dump_identities(identities: &Vec<Value>) -> anyhow::Result<()> {
    let filename = format!("gencli{}.json", Local::now().timestamp());
    info!(
        "Dumping {} relevant identities to file {}",
        identities.len(),
        filename
    );
    let mut file = File::create(filename)
        .await
        .expect("Could not create file to dump identities");
    file.write_all(serde_json::to_string(&identities).unwrap().as_bytes())
        .await?;
    info!("Dump complete");
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::*;
    use chrono::DateTime;
    use serde_json::json;

    #[tokio::test]
    async fn filter_identities_by_status_runs_with_empty_array() {
        let identities = Vec::new();
        filter_identities_by_status(identities, "Inactive");
    }
    #[tokio::test]
    async fn filter_identities_by_status_filters_different_status_out() {
        let identities = vec![json!({
            "status": "Active"
        })];
        let result = filter_identities_by_status(identities, "Inactive");
        assert!(result.is_empty());
    }
    #[tokio::test]
    async fn filter_identities_by_status_keeps_correct_filter() {
        let identities = vec![json!({
            "status": "Inactive"
        })];
        let result = filter_identities_by_status(identities, "Inactive");
        assert!(!result.is_empty());
    }

    #[tokio::test]
    async fn filter_identities_by_lastmodified_runs_with_empty_array() {
        let identities = Vec::new();
        filter_identities_by_lastmodified_older_than(identities, 180);
    }

    #[tokio::test]
    async fn filter_identities_by_lastmodified_older_than_0_finds_now() {
        let now = chrono::Utc::now();
        let identities = vec![json!({
            "lastModificationDateUtc": now
        })];
        let result = filter_identities_by_lastmodified_older_than(identities, 0);
        assert!(!result.is_empty());
    }

    #[tokio::test]
    async fn filter_identities_by_lastmodified_finds_entry_older_than_1_day() {
        let now = chrono::Utc::now();

        let yesterday =
            DateTime::from_timestamp(now.timestamp() - 86401, now.timestamp_subsec_nanos());

        let identities = vec![json!({
            "lastModificationDateUtc": yesterday
        })];
        let result = filter_identities_by_lastmodified_older_than(identities, 1);
        dbg!(&result);
        assert!(!result.is_empty());
    }
    #[tokio::test]
    async fn filter_identities_by_lastmodified_older_than_works_1_day_offset_ignores_now() {
        let now = chrono::Utc::now();
        let identities = vec![json!({
            "lastModificationDateUtc": now
        })];
        let result = filter_identities_by_lastmodified_older_than(identities, 1);
        assert!(result.is_empty());
    }
}
