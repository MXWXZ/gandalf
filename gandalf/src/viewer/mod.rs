use anyhow::Result;
use sea_orm::DatabaseTransaction;

use crate::{api::Condition, entity, hyuuid::HyUuid};

pub mod clients;
pub mod groups;
pub mod settings;
pub mod users;

/// Find merged user `uid` clients.
pub async fn find_merged_client(
    db: &DatabaseTransaction,
    uid: &HyUuid,
) -> Result<Vec<entity::clients::Model>> {
    let mut ret = clients::ClientViewer::find_by_user(db, uid).await?;
    let ug = groups::GroupViewer::find_user_group(db, uid, Condition::default(), false)
        .await?
        .0;
    for m in ug {
        let gc = clients::ClientViewer::find_by_group(db, &m.id).await?;
        ret.extend(gc);
    }
    Ok(ret)
}
