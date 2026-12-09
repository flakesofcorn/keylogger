use crossterm::event::{self, Event, KeyCode, KetEventKind};
use std::time::Duration;

pub fn monitor_keyboard() -> anyhow::Result<()> {
    println("Keyboard monitor active.")
    println("Press ESC to exit. \n")

    
    loop {
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Release {
                    continue;
                }

                if key.kind == KeyCode::Esc {
                    println!("Monitoring stopped.")
                    break;
                }

                println!("Key event: {:?}", key.code)
            }
        }
    }
    ok(())
}

