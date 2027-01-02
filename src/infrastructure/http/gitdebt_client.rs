use shaku::Interface;

use crate::domain::repositories::trending_repository::TrendingRepositoryInfo;
use crate::Result;

#[async_trait::async_trait]
pub trait GitdebtClientInterface: Interface + std::fmt::Debug {
    async fn fetch_trending_repositories(
        &self,
        language: Option<&str>,
        period: &str,
    ) -> Result<Vec<TrendingRepositoryInfo>>;
}

#[cfg(not(feature = "test-mocks"))]
mod real_impl {
    use super::*;

    use reqwest::Client;
    use serde::Deserialize;

    use std::time::Duration;

    use crate::GitTypeError;

    #[derive(Debug, Clone, shaku::Component)]
    #[shaku(interface = GitdebtClientInterface)]
    pub struct GitdebtClient {
        #[shaku(default)]
        client: Client,
    }

    impl GitdebtClient {
        pub fn new() -> Self {
            Self {
                client: Client::new(),
            }
        }

        fn convert_api_response(&self, api_response: ApiResponse) -> Vec<TrendingRepositoryInfo> {
            api_response
                .repos
                .into_iter()
                .map(|row| TrendingRepositoryInfo {
                    repo_name: row.repo,
                    primary_language: row.language,
                    stars: row.stars,
                    stars_gained: row.velocity.unwrap_or(0),
                })
                .collect()
        }
    }

    impl Default for GitdebtClient {
        fn default() -> Self {
            Self::new()
        }
    }

    #[async_trait::async_trait]
    impl GitdebtClientInterface for GitdebtClient {
        async fn fetch_trending_repositories(
            &self,
            language: Option<&str>,
            period: &str,
        ) -> Result<Vec<TrendingRepositoryInfo>> {
            let window = match period {
                "weekly" => 7,
                "monthly" => 30,
                _ => 1,
            };
            let url = format!(
                "https://api.gitdebt.com/api/leaderboard.json?metric=velocity&window={}&language={}",
                window,
                urlencoding::encode(language.unwrap_or_default())
            );

            let response = self
                .client
                .get(&url)
                .header("User-Agent", "gittype")
                .header("Accept", "application/json")
                .timeout(Duration::from_secs(10))
                .send()
                .await?;

            if !response.status().is_success() {
                return Err(GitTypeError::ApiError(format!(
                    "gitdebt API request failed: {}",
                    response.status()
                )));
            }

            let api_response: ApiResponse = response.json().await?;
            let repositories = self.convert_api_response(api_response);

            Ok(repositories)
        }
    }

    #[derive(Deserialize)]
    struct ApiResponse {
        repos: Vec<RowData>,
    }

    #[derive(Deserialize)]
    struct RowData {
        repo: String,
        language: Option<String>,
        stars: u64,
        velocity: Option<u64>,
    }
}

#[cfg(feature = "test-mocks")]
mod mock_impl {
    use super::*;

    #[derive(Debug, Clone, shaku::Component)]
    #[shaku(interface = GitdebtClientInterface)]
    pub struct GitdebtClient;

    impl GitdebtClient {
        pub fn new() -> Self {
            Self
        }

        pub async fn fetch_trending_repositories(
            &self,
            _language: Option<&str>,
            _period: &str,
        ) -> Result<Vec<TrendingRepositoryInfo>> {
            // Return empty vec for tests (no HTTP requests)
            Ok(Vec::new())
        }
    }

    impl Default for GitdebtClient {
        fn default() -> Self {
            Self::new()
        }
    }

    #[async_trait::async_trait]
    impl GitdebtClientInterface for GitdebtClient {
        async fn fetch_trending_repositories(
            &self,
            language: Option<&str>,
            period: &str,
        ) -> Result<Vec<TrendingRepositoryInfo>> {
            GitdebtClient::fetch_trending_repositories(self, language, period).await
        }
    }
}

#[cfg(not(feature = "test-mocks"))]
pub use real_impl::GitdebtClient;

#[cfg(feature = "test-mocks")]
pub use mock_impl::GitdebtClient;
