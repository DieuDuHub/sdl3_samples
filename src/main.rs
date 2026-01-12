use sdl3::event::Event;
use sdl3::keyboard::Keycode;
use sdl3::pixels::Color;
use sdl3::rect::Rect;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialiser SDL3
    let sdl_context = sdl3::init()?;
    let video_subsystem = sdl_context.video()?;

    // Créer une fenêtre
    let window = video_subsystem
        .window("SDL3 Example - Appuyez sur ESC pour quitter", 800, 600)
        .position_centered()
        .build()?;

    // Créer un renderer
    let mut canvas = window.into_canvas();

    // Couleur de fond
    canvas.set_draw_color(Color::RGB(30, 30, 50));
    canvas.clear();
    canvas.present();

    // Boucle d'événements
    let mut event_pump = sdl_context.event_pump()?;
    let mut running = true;
    let mut rect_x: i32 = 350;
    let mut rect_y: i32 = 250;

    while running {
        // Gérer les événements
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => {
                    running = false;
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Left),
                    ..
                } => {
                    rect_x = rect_x.saturating_sub(10);
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Right),
                    ..
                } => {
                    rect_x = (rect_x + 10).min(750);
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Up),
                    ..
                } => {
                    rect_y = rect_y.saturating_sub(10);
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Down),
                    ..
                } => {
                    rect_y = (rect_y + 10).min(550);
                }
                _ => {}
            }
        }

        // Dessiner
        canvas.set_draw_color(Color::RGB(30, 30, 50));
        canvas.clear();

        // Dessiner un rectangle rouge contrôlable
        canvas.set_draw_color(Color::RGB(255, 50, 50));
        canvas.fill_rect(Rect::new(rect_x, rect_y, 100, 100))?;

        // Dessiner un cercle (approximé avec des rectangles)
        canvas.set_draw_color(Color::RGB(50, 200, 50));
        for angle in 0..360 {
            let rad = (angle as f64).to_radians();
            let x = 400 + (rad.cos() * 80.0) as i32;
            let y = 300 + (rad.sin() * 80.0) as i32;
            canvas.fill_rect(Rect::new(x, y, 2, 2))?;
        }

        canvas.present();

        // Limiter le framerate
        std::thread::sleep(std::time::Duration::from_millis(16));
    }

    Ok(())
}
