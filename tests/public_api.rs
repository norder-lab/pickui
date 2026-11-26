use pickui::{MenuOptions, MenuOutcome, SelectKey, run_menu};

#[test]
fn public_types_and_api_signature_match_design() {
    let options = MenuOptions {
        title: "Launcher".to_string(),
        items: vec!["Build".to_string(), "Test".to_string()],
        enable_command_mode: true,
    };

    assert_eq!(options.title, "Launcher");
    assert_eq!(options.items.len(), 2);
    assert!(options.enable_command_mode);

    let selected_lower = MenuOutcome::Selected {
        index: 0,
        key: SelectKey::LowerO,
    };
    let selected_upper = MenuOutcome::Selected {
        index: 1,
        key: SelectKey::UpperO,
    };
    let cmd = MenuOutcome::Command(vec!["add".to_string(), "foo".to_string()]);
    let cancelled = MenuOutcome::Cancelled;

    assert_ne!(selected_lower, selected_upper);
    assert_ne!(cmd, cancelled);

    // Ensure run_menu has exact function signature fn(MenuOptions) -> std::io::Result<MenuOutcome>
    let _fn_ptr: fn(MenuOptions) -> std::io::Result<MenuOutcome> = run_menu;
}
