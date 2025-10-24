use sea_orm::{ColumnTrait, FromJsonQueryResult};
use serde::{Deserialize, Serialize, Serializer};

pub mod clients;
pub mod groups;
pub mod settings;
pub mod user_client_links;
pub mod user_group_links;
pub mod user_histories;
pub mod users;

#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize, FromJsonQueryResult)]
pub struct VecString(pub Vec<String>);

pub fn vec_u8<S>(data: &[u8], serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.serialize_str(&String::from_utf8_lossy(data))
}

pub fn option_vec_u8<S>(data: &Option<Vec<u8>>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    match data {
        Some(x) => vec_u8(x, serializer),
        None => serializer.serialize_none(),
    }
}

pub trait DefaultColumnTrait {
    fn get_created_at() -> impl ColumnTrait;
    fn get_updated_at() -> impl ColumnTrait;
}
