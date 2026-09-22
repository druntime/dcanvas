use std::f32::consts::PI;

use dcanvas::{Brush, Canvas, Error, Gradient};

pub fn render<C: Canvas>(canvas: &mut C) -> Result<(), Error> {
    canvas.clear();

    set_transform(canvas);

    draw_sky(canvas)?;
    draw_stars(canvas);

    Ok(())
}

fn set_transform<C: Canvas>(canvas: &mut C) {
    let desired_width = 1200.0;
    let desired_height = 760.0;

    let width = canvas.width();
    let height = canvas.height();

    let scale = 
        (width / desired_width).min(
        height / desired_height);
    
    let offset_x = (width - desired_width * scale) / 2.0;
    let offset_y = (height - desired_height * scale) / 2.0;
    
    canvas.set_transform(
        scale, 0.0,
        0.0, scale,
        offset_x, offset_y
    );
}

fn draw_sky<C: Canvas>(canvas: &mut C) -> Result<(), Error> {
    let width = 1200.0;
    let height = 760.0;

    let mut gradient = canvas.create_linear_gradient(0.0, 0.0, 0.0, height);

    gradient.add_color_stop(0.0, 0.027, 0.043, 0.125, 1.0)?;
    gradient.add_color_stop(0.35, 0.067, 0.106, 0.259, 1.0)?;
    gradient.add_color_stop(0.65, 0.161, 0.231, 0.384, 1.0)?;
    gradient.add_color_stop(1.0, 0.541, 0.443, 0.502, 1.0)?;

    canvas.set_fill_style(Brush::Gradient(gradient));

    canvas.begin_path();
    canvas.rectangle(0.0, 0.0, width, height);
    canvas.fill();

    // subtle atmospheric glow near horizon
    let mut glow = canvas.create_radial_gradient(
        width * 0.52,
        height * 0.66,
        20.0,
        width * 0.52,
        height * 0.66,
        420.0,
    )?;

    glow.add_color_stop(0.0, 1.0, 0.745, 0.510, 0.22)?;
    glow.add_color_stop(1.0, 1.0, 0.745, 0.510, 0.0)?;

    canvas.set_fill_style(Brush::Gradient(glow));
    canvas.begin_path();
    canvas.rectangle(0.0, 0.0, width, height);
    canvas.fill();

    Ok(())
}

fn draw_stars<C: Canvas>(canvas: &mut C) {
    let stars = vec![
        (78, 82, 2.0),
        (145, 145, 1.2),
        (206, 61, 1.6),
        (271, 118, 1.1),
        (337, 77, 1.8),
        (405, 142, 1.2),
        (467, 62, 1.4),
        (528, 104, 2.0),
        (594, 54, 1.1),
        (654, 132, 1.7),
        (715, 77, 1.2),
        (778, 150, 1.6),
        (846, 64, 1.2),
        (903, 112, 1.8),
        (967, 72, 1.1),
        (1032, 137, 1.7),
        (1101, 58, 1.3),
        (1152, 165, 1.6),
        (112, 214, 1.0),
        (318, 190, 1.0),
        (522, 214, 1.1),
        (745, 200, 1.0),
        (1012, 215, 1.2),
    ];

    for (x, y, r) in stars {
        let x = x as f32;
        let y = y as f32;

        canvas.save();
        canvas.set_global_alpha(0.45 + r / 4.0);

        canvas.set_fill_style((1.0, 0.97255, 0.87451, 1.0).into());
        draw_circle(canvas, x, y, r);
        canvas.fill();

        if r > 1.5 {
            canvas.set_global_alpha(canvas.get_global_alpha() * 0.45);

            canvas.set_stroke_style((1.0, 0.97255, 0.87451, 1.0).into());
            canvas.set_line_width(1.0);

            canvas.begin_path();
            canvas.move_to(x - r * 4.0, y);
            canvas.line_to(x + r * 4.0, y);
            canvas.move_to(x, y - r * 4.0);
            canvas.line_to(x, y + r * 4.0);
            canvas.stroke();
        }

        canvas.restore();
    }

    // larger decorative stars
    canvas.set_fill_style((1.0, 0.96078, 0.80392, 0.9).into());
    draw_star(canvas, 190.0, 94.0, 8.0, 1.8, 7, None);
    canvas.fill();

    canvas.set_fill_style((1.0, 0.96078, 0.80392, 0.8).into());
    draw_star(canvas, 920.0, 92.0, 7.0, 2.0, 5, None);
    canvas.fill();

    draw_star(canvas, 1070.0, 178.0, 5.0, 1.5, 6, None);
    canvas.fill();
}

fn draw_circle<C: Canvas>(canvas: &mut C, x: f32, y: f32, r: f32) {
    canvas.begin_path();
    canvas.arc(x, y, r, 0.0, PI * 2.0, false);
    canvas.close_path();
}

fn draw_star<C: Canvas>(
    canvas: &mut C,
    x: f32,
    y: f32,
    outer_radius: f32,
    inner_radius: f32,
    points: u8,
    rotation: Option<f32>,
) {
    let rotation = rotation.unwrap_or(-PI / 2.0);

    canvas.begin_path();

    for i in 0..points * 2 {
        let r = if i % 2 == 0 {
            outer_radius
        } else {
            inner_radius
        };
        let a = rotation + i as f32 * PI / points as f32;

        let px = x + a.cos() * r;
        let py = y + a.sin() * r;

        if i == 0 {
            canvas.move_to(px, py);
        } else {
            canvas.line_to(px, py);
        }
    }

    canvas.close_path();
}
