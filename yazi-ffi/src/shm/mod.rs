yazi_macro::mod_flat!(common);

#[cfg(all(unix, not(any(target_os = "android", target_os = "ios"))))]
yazi_macro::mod_flat!(unix);

#[cfg(windows)]
yazi_macro::mod_flat!(windows);

#[cfg(not(any(all(unix, not(any(target_os = "android", target_os = "ios"))), windows)))]
yazi_macro::mod_flat!(unsupported);
