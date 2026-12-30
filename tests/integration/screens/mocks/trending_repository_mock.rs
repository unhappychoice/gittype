use gittype::domain::repositories::trending_repository::{
    TrendingRepositoryInfo, TrendingRepositoryInterface,
};
use gittype::Result;

pub struct MockTrendingRepository;

impl MockTrendingRepository {
    pub fn new() -> Self {
        MockTrendingRepository
    }
}

impl TrendingRepositoryInterface for MockTrendingRepository {
    fn get_trending_repositories_sync(
        &self,
        _key: &str,
        _language: Option<&str>,
        _period: &str,
    ) -> Result<Vec<TrendingRepositoryInfo>> {
        Ok(vec![
            TrendingRepositoryInfo {
                repo_name: "rust-lang/rust".to_string(),
                primary_language: Some("Rust".to_string()),
                stars: 85000,
                stars_gained: 120,
            },
            TrendingRepositoryInfo {
                repo_name: "tokio-rs/tokio".to_string(),
                primary_language: Some("Rust".to_string()),
                stars: 20000,
                stars_gained: 45,
            },
        ])
    }
}
