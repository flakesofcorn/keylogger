mod keyboard;

fn main() -> anyhow::Result<()> {
    println!("=====================")
    println!("  RUST SECURITY LAB   ")
    println!("=====================")
    keyboard::monitor_keyboard()?;

    ok(())
}
