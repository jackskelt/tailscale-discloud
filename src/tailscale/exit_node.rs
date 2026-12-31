const EXIT_ROUTES: [&str; 2] = ["0.0.0.0/0", "::/0"];

/// Whether both default routes are advertised, which is what makes a node offer itself as exit node.
pub fn is_exit_node_advertised(routes: &[String]) -> bool {
    EXIT_ROUTES
        .iter()
        .all(|exit| routes.iter().any(|route| route == exit))
}

/// Add or remove the default routes, keeping every other advertised route.
pub fn with_exit_routes(mut routes: Vec<String>, advertise: bool) -> Vec<String> {
    routes.retain(|route| !EXIT_ROUTES.contains(&route.as_str()));
    if advertise {
        routes.extend(EXIT_ROUTES.map(String::from));
    }
    routes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn routes(list: &[&str]) -> Vec<String> {
        list.iter().map(|r| r.to_string()).collect()
    }

    #[test]
    fn advertised_needs_both_default_routes() {
        assert!(is_exit_node_advertised(&routes(&["::/0", "0.0.0.0/0"])));
        assert!(!is_exit_node_advertised(&routes(&["0.0.0.0/0"])));
        assert!(!is_exit_node_advertised(&[]));
    }

    #[test]
    fn toggling_keeps_other_routes() {
        let on = with_exit_routes(routes(&["10.0.0.0/24", "0.0.0.0/0"]), true);
        assert_eq!(on, routes(&["10.0.0.0/24", "0.0.0.0/0", "::/0"]));
        assert_eq!(with_exit_routes(on, false), routes(&["10.0.0.0/24"]));
    }
}
