use gittype::domain::models::color_mode::ColorMode;
use gittype::domain::models::color_scheme::{ColorScheme, ThemeFile};
use gittype::domain::repositories::trending_repository::TrendingRepositoryInfo;
use gittype::presentation::tui::views::trending_repository_selection::RepositoryListView;
use gittype::presentation::ui::colors::Colors;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::ListState;
use ratatui::Terminal;

fn default_colors() -> Colors {
    let json = include_str!("../../../../assets/themes/default.json");
    let theme: ThemeFile = serde_json::from_str(json).unwrap();
    Colors::new(ColorScheme::from_theme_file(&theme, &ColorMode::Dark))
}

fn repository(repo_name: &str, primary_language: Option<&str>) -> TrendingRepositoryInfo {
    TrendingRepositoryInfo {
        repo_name: repo_name.to_string(),
        primary_language: primary_language.map(str::to_string),
        stars: 100,
        stars_gained: 10,
    }
}

fn buffer_text(buffer: &Buffer) -> String {
    (0..buffer.area.height)
        .map(|row| {
            (0..buffer.area.width)
                .map(|column| buffer[(column, row)].symbol().to_string())
                .collect::<Vec<_>>()
                .join("")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn render_truncates_long_fields_and_uses_missing_value_fallbacks() {
    let colors = default_colors();
    let backend = TestBackend::new(120, 8);
    let mut terminal = Terminal::new(backend).unwrap();
    let mut list_state = ListState::default();
    let repositories = vec![
        repository(
            "owner/repository-name-that-is-far-longer-than-the-column",
            Some("Rust"),
        ),
        repository("owner/no-metadata", None),
    ];

    terminal
        .draw(|frame| {
            RepositoryListView::render(
                frame,
                Rect::new(0, 0, 120, 8),
                &repositories,
                &mut list_state,
                &colors,
            );
        })
        .unwrap();

    let text = buffer_text(terminal.backend().buffer());

    assert!(text.contains("owner/repository-name-that-is-fa..."));
    assert!(text.contains("(Unknown)"));
    assert!(text.contains("100 stars (+10)"));
}

#[test]
fn render_keeps_the_star_gain_visible_on_a_narrow_terminal() {
    let colors = default_colors();
    let backend = TestBackend::new(66, 6);
    let mut terminal = Terminal::new(backend).unwrap();
    let mut list_state = ListState::default();
    let repositories = vec![TrendingRepositoryInfo {
        repo_name: "owner/repository-with-a-long-name".to_string(),
        primary_language: Some("TypeScript".to_string()),
        stars: 85000,
        stars_gained: 120,
    }];

    terminal
        .draw(|frame| {
            RepositoryListView::render(
                frame,
                Rect::new(0, 0, 66, 6),
                &repositories,
                &mut list_state,
                &colors,
            );
        })
        .unwrap();

    let text = buffer_text(terminal.backend().buffer());

    assert!(text.contains("..."));
    assert!(text.contains("(TypeScript)"));
    assert!(text.contains("85000 stars (+120)"));
}
