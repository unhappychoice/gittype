use crate::domain::repositories::trending_repository::TrendingRepositoryInfo;
use crate::presentation::ui::Colors;
use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Padding},
    Frame,
};

const NAME_MAX_WIDTH: usize = 35;
const NAME_MIN_WIDTH: usize = 20;
// Borders and padding, the rank ("10. ") and the language column.
const FIXED_WIDTH: usize = 4 + 4 + 13;

pub struct RepositoryListView;

impl RepositoryListView {
    fn stats(repo: &TrendingRepositoryInfo) -> String {
        format!("{} stars (+{})", repo.stars, repo.stars_gained)
    }

    // The name column gives way first, so the star gain stays visible on narrow terminals.
    fn name_width(area: Rect, repositories: &[TrendingRepositoryInfo]) -> usize {
        let stats_width = repositories
            .iter()
            .map(|repo| Self::stats(repo).len())
            .max()
            .unwrap_or(0);
        (area.width as usize)
            .saturating_sub(FIXED_WIDTH + stats_width)
            .clamp(NAME_MIN_WIDTH, NAME_MAX_WIDTH)
    }

    pub fn render(
        frame: &mut Frame,
        area: Rect,
        repositories: &[TrendingRepositoryInfo],
        list_state: &mut ListState,
        colors: &Colors,
    ) {
        let name_width = Self::name_width(area, repositories);
        let items: Vec<ListItem> = repositories
            .iter()
            .enumerate()
            .map(|(i, repo)| {
                let language = repo.primary_language.as_deref().unwrap_or("Unknown");

                // Truncate repository name if too long (safe for UTF-8)
                let truncated_repo_name = if repo.repo_name.chars().count() > name_width {
                    let truncated: String = repo.repo_name.chars().take(name_width - 3).collect();
                    format!("{}...", truncated)
                } else {
                    repo.repo_name.clone()
                };

                let line_spans = vec![
                    Span::styled(
                        format!("{:2}. ", i + 1),
                        Style::default().fg(colors.text_secondary()),
                    ),
                    Span::styled(
                        format!("{:<name_width$}", truncated_repo_name),
                        Style::default()
                            .fg(colors.text())
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        format!("{:>12} ", format!("({})", language)),
                        Style::default().fg(colors.success()),
                    ),
                    Span::styled(
                        Self::stats(repo),
                        Style::default().fg(colors.text_secondary()),
                    ),
                ];

                ListItem::new(Line::from(line_spans))
            })
            .collect();

        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(colors.border()))
                    .title("Trending Repositories")
                    .title_style(
                        Style::default()
                            .fg(colors.text())
                            .add_modifier(Modifier::BOLD),
                    )
                    .padding(Padding::uniform(1)),
            )
            .style(Style::default().fg(colors.text()))
            .highlight_style(
                Style::default()
                    .bg(colors.background_secondary())
                    .add_modifier(Modifier::BOLD),
            );
        frame.render_stateful_widget(list, area, list_state);
    }
}
