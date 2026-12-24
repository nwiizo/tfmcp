use anyhow::Result;
use std::fs;
use tfmcp::core::tfmcp::TfMcp;

#[test]
fn selecting_a_project_does_not_generate_terraform_configuration() -> Result<()> {
    let root = tempfile::tempdir()?;
    let empty = root.path().join("empty");
    fs::create_dir(&empty)?;
    let mut app = TfMcp::new(None, Some(empty.display().to_string()))?;
    assert_eq!(app.get_project_directory(), empty);
    assert!(fs::read_dir(&empty)?.next().is_none());

    let other = root.path().join("other");
    fs::create_dir(&other)?;
    let project = other.join("project.tf.json");
    fs::write(&project, "{}")?;
    app.change_project_directory(other.display().to_string())?;
    assert_eq!(app.get_project_directory(), other);
    assert_eq!(fs::read_to_string(&project)?, "{}");
    assert!(!other.join("main.tf").exists());

    let new_dir = root.path().join("new");
    app.change_project_directory(new_dir.display().to_string())?;
    assert!(fs::read_dir(&new_dir)?.next().is_none());

    assert!(
        app.change_project_directory(project.display().to_string())
            .is_err()
    );
    assert_eq!(app.get_project_directory(), new_dir);
    Ok(())
}
