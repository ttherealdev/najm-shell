# Ideas for later

Not started, and not being worked on. Sizes are rough guesses in lines of Rust.
The phone app has its own page: [phone-app.md](phone-app.md).

## Game hub (~2,000)

A full-screen launcher for a controller: Steam and Heroic games with covers, play time, FPS and the
controller's battery. It opens with the PS button. Reading a controller live is already there
(`crates/shell/src/services/gadgets.rs`).

## Theme store (~1,500)

Your whole look (wallpaper, colours, bar, plugins) as one file or link. Others see it before they
install it, and can undo it.

## Time machine for the desktop (~1,200)

Remembers which apps are open, where they are and on which workspace. Pick "Study" or "Gaming" and
everything opens in its place, also after a reboot. The limit: apps come back in the right place, but
not always with the same document or tab.
