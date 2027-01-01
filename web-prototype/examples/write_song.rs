//! Writes the built-in song to the path given as the only argument (used by `build.py`).

fn main() -> std::io::Result<()> {
    let path = std::env::args_os()
        .nth(1)
        .expect("usage: write_song <out.mid>");
    std::fs::write(path, web_prototype::song::ode_to_joy())
}
