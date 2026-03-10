use macroquad::prelude::*;

const RADIUS: f32 = 10.0;
const EPS: f32 = 1.0;
const ACCURACY: i16 = 1000;

pub fn draw_dot(dot: &Vec2) {
    draw_circle(dot.x, dot.y, RADIUS, RED);
}

pub fn combination_table(n: usize) -> Vec<f32> {
    let mut result = Vec::with_capacity(n + 1);
    result.push(1.0);
    for i in 1..=n {
        let next = result.last().unwrap() * (((n - i) as f32 + 1.0) / (i as f32));
        result.push(next);
    }
    result
}

pub fn naive_bezier(t: f32, points: &Vec<Vec2>, combs: &Vec<f32>) -> Vec2 {
    if points.is_empty() {
        return Vec2::ZERO;
    }
    let n = points.len() - 1;
    points.iter().enumerate().fold(Vec2::ZERO, |acc, (i, p)| {
        acc + combs[i] * (1.0 - t).powi((n - i) as i32) * t.powi(i as i32) * *p
    })
}



#[macroquad::main("Bezier Curves")]
async fn main() {
    let mut dots: Vec<Vec2> = Vec::new();
    let mut dragging: Option<usize> = None;
    loop {
        clear_background(WHITE);
        if is_mouse_button_down(MouseButton::Left) {
            let pos = Vec2::from(mouse_position());

            if let Some(i) = dragging {
                dots[i].x = pos.x;
                dots[i].y = pos.y;
            } else {
                match dots
                    .iter()
                    .position(|dot| dot.distance(pos) <= RADIUS + EPS)
                {
                    Some(i) => dragging = Some(i),
                    None => dots.push(pos),
                }
            }
        } else {
            dragging = None;
        }

        dots.iter().for_each(|dot| draw_dot(&dot));
        if !dots.is_empty() {
            let combs = combination_table(dots.len() - 1);
            let mut prev = naive_bezier(0.0, &dots, &combs);
            for t in 0..ACCURACY {
                let t = f32::from(t) * 1.0 / (ACCURACY as f32);
                let dot = naive_bezier(t, &dots, &combs);
                draw_circle(dot.x, dot.y, 3.0, BLACK);
                draw_line(prev.x, prev.y, dot.x, dot.y, 5.0, BLACK);
                prev = dot;
            }
            for i in 0..(dots.len() - 1) {
                draw_line(dots[i].x, dots[i].y, dots[i + 1].x, dots[i + 1].y, 3.0, RED);
            }
        }

        next_frame().await
    }
}
