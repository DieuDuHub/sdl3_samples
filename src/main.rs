use sdl3::event::Event;
use sdl3::keyboard::Keycode;
use sdl3::pixels::Color;
use sdl3::rect::Rect;
use sdl3::render::BlendMode;

// Function to draw a projected shadow from a light source
// The shadow is cast in the direction opposite to the light
fn draw_shadow(
    canvas: &mut sdl3::render::Canvas<sdl3::video::Window>,
    obj_x: i32,
    obj_y: i32,
    obj_size: u32,
    light_x: i32,
    light_y: i32,
) -> Result<(), Box<dyn std::error::Error>> {
    // Step 1: Calculate the direction vector from light to object center
    // dx and dy represent the direction the shadow should be cast
    let dx = (obj_x + obj_size as i32 / 2) - light_x;
    let dy = (obj_y + obj_size as i32 / 2) - light_y;
    
    // Step 2: Calculate the distance between light and object
    // This is used to normalize the direction vector
    let distance = ((dx * dx + dy * dy) as f64).sqrt();
    
    // Skip shadow rendering if object is too close to the light source
    if distance < 50.0 {
        return Ok(()); // Too close to the light
    }
    
    // Step 3: Calculate shadow projection
    // Shadow extends in the direction away from the light
    let shadow_length = 300.0; // Maximum shadow projection distance
    
    // Normalize the direction vector (dx/distance, dy/distance)
    // and multiply by shadow_length to get the shadow end position
    let shadow_end_x = obj_x + ((dx as f64 / distance) * shadow_length) as i32;
    let shadow_end_y = obj_y + ((dy as f64 / distance) * shadow_length) as i32;
    
    // Step 4: Render shadow with smooth gradient
    // Use alpha blending to create a soft, fading shadow effect
    canvas.set_blend_mode(BlendMode::Blend);
    
    // Draw 100 layers with decreasing opacity to create smooth gradient
    for offset in 0..100 {
        // Alpha decreases as we move away from the object (1.5 per layer)
        let alpha = (160.0 - (offset as f64 * 1.5)).max(0.0) as u8;
        canvas.set_draw_color(Color::RGBA(0, 0, 0, alpha));
        
        // Progress from 0.0 (at object) to 1.0 (at shadow end)
        let progress = offset as f64 / 100.0;
        
        // Interpolate position between object and shadow end
        let current_x = obj_x + ((shadow_end_x - obj_x) as f64 * progress) as i32;
        let current_y = obj_y + ((shadow_end_y - obj_y) as f64 * progress) as i32;
        
        // Shadow expands gradually (0.8 pixels per layer)
        let current_size = obj_size + (offset as f64 * 0.8) as u32;
        
        canvas.fill_rect(Rect::new(
            current_x - (offset as f64 * 0.4) as i32,
            current_y - (offset as f64 * 0.4) as i32,
            current_size,
            current_size,
        ))?;
    }
    
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialiser SDL3
    let sdl_context = sdl3::init()?;
    let video_subsystem = sdl_context.video()?;

    // Créer une fenêtre
    let window = video_subsystem
        .window("SDL3 - Ombres Projetées", 800, 600)
        .position_centered()
        .build()?;

    // Créer un renderer
    let mut canvas = window.into_canvas();

    // Position fixe de la source lumineuse
    let light_x: i32 = 400;
    let light_y: i32 = 100;
    
    // Boucle d'événements
    let mut event_pump = sdl_context.event_pump()?;
    let mut running = true;
    let mut mouse_x: i32 = 400;
    let mut mouse_y: i32 = 300;
    let square_size: u32 = 60;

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
                Event::MouseMotion { x, y, .. } => {
                    mouse_x = x as i32;
                    mouse_y = y as i32;
                }
                _ => {}
            }
        }

        // Dessiner le fond gris
        canvas.set_draw_color(Color::RGB(150, 150, 150));
        canvas.clear();

        // Dessiner l'ombre du carré
        draw_shadow(
            &mut canvas,
            mouse_x - square_size as i32 / 2,
            mouse_y - square_size as i32 / 2,
            square_size,
            light_x,
            light_y,
        )?;

        // Dessiner le carré (curseur de la souris)
        canvas.set_draw_color(Color::RGB(80, 120, 200));
        canvas.fill_rect(Rect::new(
            mouse_x - square_size as i32 / 2,
            mouse_y - square_size as i32 / 2,
            square_size,
            square_size,
        ))?;

        // Draw the light source (static position)
        // Uses additive blending to create a glowing effect
        canvas.set_blend_mode(BlendMode::Add);
        
        // Draw concentric circles with decreasing opacity for smooth radial gradient
        for radius in (0..100).rev() {
            // Alpha increases towards the center (higher near light source)
            let alpha = ((radius as f32 / 100.0) * 140.0) as u8;
            canvas.set_draw_color(Color::RGBA(255, 255, 200, alpha)); // Warm yellow light
            
            // Draw full circle by plotting points at each degree
            for angle in 0..360 {
                let rad = (angle as f64).to_radians();
                let x = light_x + (rad.cos() * radius as f64) as i32;
                let y = light_y + (rad.sin() * radius as f64) as i32;
                canvas.fill_rect(Rect::new(x, y, 1, 1))?;
            }
        }

        canvas.present();

        // Limiter le framerate
        std::thread::sleep(std::time::Duration::from_millis(16));
    }

    Ok(())
}
