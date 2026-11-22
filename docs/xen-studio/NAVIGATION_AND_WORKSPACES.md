# Navigation and workspaces

Mission 008 · November 21, 2026

The application opens in Download. Home links to Download and Studio. Settings controls the download destination and the opt-in clipboard shortcut. Help includes the local editing workflow, keyboard shortcuts, privacy and version. The shell includes native File, Edit, View, Tools, Window and Help menus, a project/save indicator, and an activity footer.

Download state and dispatch stay in the app-lifetime React component. Navigation hides the Download DOM without replacing its state, worker, operation ID, or cancellation reference. Studio also stays mounted. Leaving Studio pauses the preview player and preserves the project, trim, inspector and player position. A separate native Studio lane handles one operation at a time and shares the existing bounded shutdown accounting. One download can continue while Studio imports, plays, trims or saves. Rendering resources can compete on the same device.

Ctrl+N creates a project, Ctrl+I imports, Ctrl+O opens, Ctrl+S saves, Ctrl+Shift+S saves a new project file and Ctrl+E starts export. When a project or draft is dirty, replacing it or closing XEN offers Save, Discard and Keep editing. Imported projects never grant media access automatically across a restart. Locate the original through the native picker to reattach it.