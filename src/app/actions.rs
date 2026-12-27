//! The commands of the app.

use gpui::actions;

actions!(
    app_shell,
    [
        Quit,
        ToggleFullScreen,
        ToggleRightDock,
        OpenExtensions,
        OpenFiles,
        ToggleFilePicker,
        CloseFile,
        OpenDiagnostics,
        OpenKeymap,
        ToggleThemeSelector,
        OpenRecent1,
        OpenRecent2,
        OpenRecent3,
        OpenRecent4,
        OpenRecent5
    ]
);
