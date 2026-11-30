#![forbid(unsafe_code)]
//! SigmaOS Lightdash integration: metric and chart management.
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LightdashError {
    #[error("metric not found: {0}")]
    MetricNotFound(String),
    #[error("invalid definition: {0}")]
    InvalidDefinition(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MetricType {
    Count,
    Sum,
    Average,
    Min,
    Max,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LightdashMetric {
    pub id: String,
    pub label: String,
    pub metric_type: MetricType,
    pub field: String,
}
impl LightdashMetric {
    pub fn new(
        id: &str,
        label: &str,
        metric_type: MetricType,
        field: &str,
    ) -> Result<Self, LightdashError> {
        if field.is_empty() {
            return Err(LightdashError::InvalidDefinition(
                "field cannot be empty".into(),
            ));
        }
        Ok(Self {
            id: id.into(),
            label: label.into(),
            metric_type,
            field: field.into(),
        })
    }
}

pub struct LightdashManager {
    metrics: Vec<LightdashMetric>,
}
impl LightdashManager {
    pub fn new() -> Self {
        Self { metrics: vec![] }
    }
    pub fn add_metric(&mut self, m: LightdashMetric) {
        self.metrics.push(m);
    }
    pub fn get_metric(&self, id: &str) -> Result<&LightdashMetric, LightdashError> {
        self.metrics
            .iter()
            .find(|m| m.id == id)
            .ok_or_else(|| LightdashError::MetricNotFound(id.into()))
    }
    pub fn filter_by_type(&self, t: &MetricType) -> Vec<&LightdashMetric> {
        self.metrics
            .iter()
            .filter(|m| &m.metric_type == t)
            .collect()
    }
}
impl Default for LightdashManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add_and_get_metric_aaa() {
        // Arrange
        let mut mgr = LightdashManager::new();
        let m = LightdashMetric::new("revenue_sum", "Total Revenue", MetricType::Sum, "revenue")
            .unwrap();
        // Act
        mgr.add_metric(m);
        // Assert
        assert_eq!(
            mgr.get_metric("revenue_sum").unwrap().metric_type,
            MetricType::Sum
        );
    }
    #[test]
    fn test_filter_by_type_aaa() {
        // Arrange
        let mut mgr = LightdashManager::new();
        mgr.add_metric(LightdashMetric::new("cnt", "Count", MetricType::Count, "id").unwrap());
        mgr.add_metric(
            LightdashMetric::new("avg_price", "Avg Price", MetricType::Average, "price").unwrap(),
        );
        // Act
        let counts = mgr.filter_by_type(&MetricType::Count);
        // Assert
        assert_eq!(counts.len(), 1);
    }
    #[test]
    fn test_metric_not_found_aaa() {
        // Arrange
        let mgr = LightdashManager::new();
        // Act / Assert
        assert!(matches!(
            mgr.get_metric("x"),
            Err(LightdashError::MetricNotFound(_))
        ));
    }
    #[test]
    fn test_invalid_field_aaa() {
        // Arrange / Act
        let result = LightdashMetric::new("bad", "Bad", MetricType::Sum, "");
        // Assert
        assert!(matches!(result, Err(LightdashError::InvalidDefinition(_))));
    }

    #[test]
    fn test_metric_fields_preserved_aaa() {
        // Arrange / Act
        let m = LightdashMetric::new("m1", "Label", MetricType::Average, "price").unwrap();
        // Assert
        assert_eq!(m.field, "price");
        assert_eq!(m.label, "Label");
        assert_eq!(m.metric_type, MetricType::Average);
    }

    #[test]
    fn test_filter_by_type_multiple_matches_aaa() {
        // Arrange
        let mut mgr = LightdashManager::new();
        mgr.add_metric(LightdashMetric::new("a", "A", MetricType::Sum, "x").unwrap());
        mgr.add_metric(LightdashMetric::new("b", "B", MetricType::Sum, "y").unwrap());
        mgr.add_metric(LightdashMetric::new("c", "C", MetricType::Min, "z").unwrap());
        // Act / Assert
        assert_eq!(mgr.filter_by_type(&MetricType::Sum).len(), 2);
        assert_eq!(mgr.filter_by_type(&MetricType::Max).len(), 0);
    }

    #[test]
    fn test_metric_type_values_aaa() {
        // Arrange / Assert
        assert_eq!(MetricType::Count, MetricType::Count);
        assert_ne!(MetricType::Min, MetricType::Max);
    }

    #[test]
    fn test_empty_manager_metric_not_found_aaa() {
        // Arrange
        let mgr = LightdashManager::new();
        // Act / Assert
        assert!(matches!(
            mgr.get_metric("none"),
            Err(LightdashError::MetricNotFound(_))
        ));
    }

    #[test]
    fn test_all_metric_types_accepted_aaa() {
        // Arrange / Act / Assert
        for t in [
            MetricType::Count,
            MetricType::Sum,
            MetricType::Average,
            MetricType::Min,
            MetricType::Max,
        ] {
            assert!(LightdashMetric::new("m", "L", t, "f").is_ok());
        }
    }
}
