pub fn get_script() -> Vec<String> {
    #[cfg(debug_assertions)]
    return vec![
        "go west".to_string(),
        "go north".to_string(),
        "look".to_string(),
        "take flashlight".to_string(),
        "examine flashlight".to_string(),
        "use flashlight".to_string(),
        "go south".to_string(),
        "go east".to_string(), // back in entrance
    ];

    vec![]
}
