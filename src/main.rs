use crossterm::{
    ExecutableCommand,
    cursor::{Hide},
    terminal::{self, EnterAlternateScreen},
};

use std::{
    error::Error,
    io,
    sync::mpsc::{self, Receiver},
    thread,
    time::{Duration, Instant},
};

use lifegame::{
    entities::World,
    frame::{self, Drawable, Frame, new_frame},
    render,
};

fn render_screen(render_rx: Receiver<Frame>) {
    let mut last_frame = frame::new_frame();
    let mut stdout = io::stdout();
    render::render(&mut stdout, &last_frame, &last_frame, true);
    while let Ok(curr_frame) = render_rx.recv() {
        render::render(&mut stdout, &last_frame, &curr_frame, false);
        last_frame = curr_frame;
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("Hello, world!");
    let mut stdout = io::stdout();
    terminal::enable_raw_mode()?;
    stdout.execute(EnterAlternateScreen)?;
    stdout.execute(Hide)?;

    let (render_tx, render_rx) = mpsc::channel();
    let _ = thread::spawn(move || {
        render_screen(render_rx);
    });

    //Game loop
    let mut instant = Instant::now();
    let mut world = World::new();

    loop {
        let delta = instant.elapsed();
        instant = Instant::now();
        let mut curr_frame = new_frame();

        world.update(delta);

        let drawables: Vec<&dyn Drawable> = vec![&world];
        for drawable in drawables {
            drawable.draw(&mut curr_frame);
        }
        let _ = render_tx.send(curr_frame);
        thread::sleep(Duration::from_millis(10));
    }
}
