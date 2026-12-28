use hytte_api::Color;

const COLORS: [&str; 10] = [
    "#e0567a", "#d9483b", "#e08a2a", "#c9a21c", "#7fa62b", "#2f9e5c", "#22a7b0", "#3b82d6",
    "#6a63d9", "#a45bd6",
];
const USUAL: &str = "#3b82d6";

#[must_use]
pub fn usual_color() -> Color {
    Color(USUAL.to_owned())
}

#[must_use]
pub fn offered_colors(current: &Color) -> Vec<Color> {
    let unusual = Some(current.as_str()).filter(|current| !COLORS.contains(current));
    let colors = unusual.into_iter().chain(COLORS);
    colors.map(|color| Color(color.to_owned())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unusual_color_stays_on_offer() {
        assert_eq!(offered_colors(&usual_color()).len(), COLORS.len());
        let own = Color("#123456".to_owned());
        let offered = offered_colors(&own);
        assert_eq!(offered[0], own);
        assert_eq!(offered.len(), COLORS.len() + 1);
    }
}
