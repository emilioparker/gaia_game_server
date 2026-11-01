use super::Definition;

#[derive(Debug, Clone, serde::Deserialize)]
pub struct AttributeTier
{
    pub id: String,
    pub very_low: u16,
    pub low: u16,
    pub normal: u16,
    pub high: u16,
    pub very_high: u16,
}

impl Definition for AttributeTier {}
