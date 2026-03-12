pub fn get_script() -> Vec<String> {
    #[cfg(debug_assertions)]
    return vec![
        "look".to_string(),
        "examine sign".to_string(),
        "go west".to_string(),
        "go north".to_string(), // security office
        "look".to_string(),
        "take flashlight".to_string(),
        "examine flashlight".to_string(),
        "use flashlight".to_string(),
        "examine logbook".to_string(),
        "examine monitors".to_string(),
        "examine desk".to_string(),
        "examine sticky note".to_string(),
        "go south".to_string(),
        "go east".to_string(), // main entrance
        "go south".to_string(),
        "go south".to_string(), // locker room
        "examine locker".to_string(),
        "unlock locker with 1642".to_string(),
        "take restoration notes".to_string(),
        "examine restoration notes".to_string(),
        "go north".to_string(),
        "go north".to_string(), // back in the main entrance
        "go east".to_string(), // info booth
        "go east".to_string(), // multimedia room
        "go north".to_string(), // Picknick room
        "go north".to_string(), // Philips Wing room
        "examine restoration notes".to_string(),
        "examine open crate".to_string(),
        "take burner phone".to_string(),
        "examine burner phone".to_string(),
        "use burner phone".to_string(),
        "go south".to_string(),
        "go south".to_string(),
        "go west".to_string(),
        "go west".to_string(), // back in the main entrance
        "go up".to_string(), // first floor entrance
        "look".to_string(),
        "go up".to_string(), // Great Hall
        "go north".to_string(), // Gallery of Honours I
        "go north".to_string(), // Gallery of Honours II
        "look".to_string(),
        "take access badge".to_string(),
        "examine access badge".to_string(),
        "go north".to_string(), // Gallery of Honours III
        "go north".to_string(), // Nachtwacht
        "examine night watch".to_string(),
        "examine glass panel".to_string(),
        "use glass panel".to_string(), // Move glass panel to the side
        "speak dekker".to_string(),
        "speak vermeulen".to_string(),
        "take knife".to_string(),
        "examine knife".to_string(),
        "use knife".to_string()
    ];

    vec![]
}
