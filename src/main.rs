use macroquad::prelude::*;

struct Player {
    x: f32,
    y: f32,
    size: f32,
    speed: f32,
}

struct Hazard {
    x: f32,
    y: f32,
    size: f32,
    speed: f32,
}

fn rects_overlap(ax: f32, ay: f32, aw: f32, ah: f32, bx: f32, by: f32, bw: f32, bh: f32) -> bool {
    ax < bx + bw && ax + aw > bx && ay < by + bh && ay + ah > by
}

#[macroquad::main("Dodge Arena")]
async fn main() {
    let mut player = Player {
        x: screen_width() * 0.5,
        y: screen_height() - 60.0,
        size: 28.0,
        speed: 360.0,
    };

    let mut hazards: Vec<Hazard> = Vec::new();
    let mut spawn_timer = 0.0;
    let mut score = 0.0;
    let mut game_over = false;

    let hazard_color = Color::from_rgba(255, 110, 90, 255);

    loop {
        let dt = get_frame_time();
        clear_background(Color::from_rgba(18, 20, 28, 255));

        if !game_over {
            score += dt * 10.0;

            // Player Movement (WASD or Arrow Keys)
            let mut dir_x: f32 = 0.0;
            let mut dir_y: f32 = 0.0;
            if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
                dir_x -= 1.0;
            }
            if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
                dir_x += 1.0;
            }
            if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
                dir_y -= 1.0;
            }
            if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
                dir_y += 1.0;
            }

            // Normalize diagonal movement
            let len = (dir_x * dir_x + dir_y * dir_y).sqrt();
            if len > 0.0 {
                dir_x /= len;
                dir_y /= len;
            }

            player.x =
                (player.x + dir_x * player.speed * dt).clamp(0.0, screen_width() - player.size);
            player.y =
                (player.y + dir_y * player.speed * dt).clamp(0.0, screen_height() - player.size);

            // Spawn falling hazards
            spawn_timer -= dt;
            if spawn_timer <= 0.0 {
                let size = rand::gen_range(18.0, 42.0);
                hazards.push(Hazard {
                    x: rand::gen_range(0.0, (screen_width() - size).max(1.0)),
                    y: -size,
                    size,
                    speed: rand::gen_range(180.0, 340.0) + score * 3.5,
                });
                spawn_timer = (0.45 - score * 0.001).max(0.12);
            }

            // Update hazards and check collisions
            for h in &mut hazards {
                h.y += h.speed * dt;
                if rects_overlap(
                    player.x,
                    player.y,
                    player.size,
                    player.size,
                    h.x,
                    h.y,
                    h.size,
                    h.size,
                ) {
                    game_over = true;
                }
            }

            // Remove off-screen hazards
            hazards.retain(|h| h.y < screen_height() + 50.0);
        } else if is_key_pressed(KeyCode::R) {
            // Reset game state
            hazards.clear();
            player.x = screen_width() * 0.5;
            player.y = screen_height() - 60.0;
            score = 0.0;
            spawn_timer = 0.0;
            game_over = false;
        }

        // Render entities
        draw_rectangle(player.x, player.y, player.size, player.size, SKYBLUE);
        for h in &hazards {
            draw_rectangle(h.x, h.y, h.size, h.size, hazard_color);
        }

        // Render HUD
        draw_text(&format!("Score: {:.0}", score), 16.0, 32.0, 28.0, WHITE);
        draw_text(
            &format!("FPS: {}", get_fps()),
            screen_width() - 110.0,
            32.0,
            24.0,
            GRAY,
        );

        if game_over {
            let msg = "GAME OVER - Press R to Restart";
            let dims = measure_text(msg, None, 36, 1.0);
            draw_text(
                msg,
                (screen_width() - dims.width) * 0.5,
                screen_height() * 0.5,
                36.0,
                YELLOW,
            );
        }

        next_frame().await;
    }
}
