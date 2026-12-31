gpui: Use `MenuRole` to keep macOS window commands and Services when
localizing menu titles. [Update menu declarations](#migration).

## Update menu declarations

Add `role: None` to existing `Menu` literals and account for `role` in
exhaustive patterns. `Menu::new` defaults to no role.

Mark the Window menu explicitly, even if its title is English:

```rust
Menu::new("창").role(MenuRole::Window).items(window_items)
```

For one release, if no menu has the Window role, GPUI still recognizes a
top-level menu named `"Window"` on macOS and logs a warning once.

Replace `MenuItem::os_submenu("Services", SystemMenuType::Services)` with
`MenuItem::submenu(Menu::new("Services").role(MenuRole::Services))`.
`MenuItem::SystemMenu`, `MenuItem::os_submenu`, `OsMenu` and `SystemMenuType`
are deprecated and remain available for one release.

The first menu with each role wins. Platforms without the corresponding
system menu ignore the role. Roles only apply to menus passed to
`App::set_menus`, not to Dock submenus.
