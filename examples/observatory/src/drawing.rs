use std::f32::consts::PI;

use dcanvas::{
    text::{font, Alignment, Baseline, Font},
    Brush, Canvas, Error, Gradient as _, LineCap,
};

use crate::{assets, Assets};

pub fn render<C: Canvas<Pattern = assets::Pattern>>(
    canvas: &mut C,
    assets: &Assets,
) -> Result<(), Error> {
    canvas.clear();

    set_transform(canvas);

    draw_sky(canvas)?;
    draw_stars(canvas);
    draw_moon(canvas);
    draw_saturn(canvas);

    draw_distant_mountains(canvas);
    draw_main_mountain(canvas);

    draw_foreground(canvas);

    draw_forest(canvas);

    draw_observatory(canvas, assets);

    draw_overlay(canvas);

    Ok(())
}

fn set_transform<C: Canvas>(canvas: &mut C) {
    let desired_width = 1200.0;
    let desired_height = 760.0;

    let width = canvas.width();
    let height = canvas.height();

    let scale = (width / desired_width).min(height / desired_height);

    let offset_x = (width - desired_width * scale) / 2.0;
    let offset_y = (height - desired_height * scale) / 2.0;

    canvas.set_transform(scale, 0.0, 0.0, scale, offset_x, offset_y);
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

fn draw_moon<C: Canvas>(canvas: &mut C) {
    canvas.save();

    let moon_color = (1.0, 0.95686, 0.81176, 0.55);

    canvas.set_shadow_color(moon_color.0, moon_color.1, moon_color.2, moon_color.3);
    canvas.set_shadow_blur(35.0);

    canvas.set_fill_style(moon_color.into());
    draw_circle(canvas, 960.0, 185.0, 58.0);
    canvas.fill();

    canvas.set_shadow_color(0.0, 0.0, 0.0, 0.0);
    canvas.set_shadow_blur(0.0);

    // moon craters
    canvas.set_global_alpha(0.15);

    canvas.set_fill_style((0.72157, 0.61961, 0.52941, 1.0).into());

    draw_circle(canvas, 930.0, 166.0, 11.0);
    canvas.fill();

    draw_circle(canvas, 976.0, 157.0, 8.0);
    canvas.fill();

    draw_circle(canvas, 950.0, 219.0, 7.0);
    canvas.fill();

    draw_circle(canvas, 915.0, 202.0, 5.0);
    canvas.fill();

    canvas.set_fill_style((0.38431, 0.30196, 0.23137, 0.8).into());

    draw_circle(canvas, 987.0, 201.0, 13.0);
    canvas.fill();

    // crescent cutout using clipping
    canvas.set_global_alpha(0.85);

    draw_circle(canvas, 960.0, 185.0, 58.35);
    canvas.clip();

    canvas.set_fill_style((0.0, 0.0, 0.0, 1.0).into());
    draw_circle(canvas, 982.0, 170.0, 60.0);
    canvas.fill();

    canvas.restore();
}

fn draw_saturn<C: Canvas>(canvas: &mut C) {
    let radius = 38.0;

    canvas.save();

    canvas.translate(610.0, 235.0);
    canvas.rotate(2.3);
    canvas.scale(0.1, 0.1);

    // rings - back
    draw_rings(canvas, false);

    // shadow cast onto rings
    canvas.save();
    canvas.scale(1.0, 0.34);
    canvas.rotate(0.15);
    canvas.set_global_alpha(0.6);

    let mut shadow = canvas
        .create_radial_gradient(-35.0, 0.0, 5.0, -25.0, 0.0, radius * 1.7)
        .unwrap();
    shadow.add_color_stop(0.0, 0.0, 0.0, 0.0, 0.98).unwrap();
    shadow.add_color_stop(0.65, 0.0, 0.0, 0.0, 0.95).unwrap();
    shadow.add_color_stop(1.0, 0.0, 0.0, 0.0, 0.0).unwrap();

    canvas.set_fill_style(Brush::Gradient(shadow));
    canvas.begin_path();
    canvas.ellipse(
        -35.0,
        0.0,
        radius * 1.7,
        radius * 1.3,
        0.0,
        0.0,
        PI * 2.0,
        false,
    );
    canvas.fill();

    canvas.set_global_alpha(1.0);
    canvas.restore();

    // planet
    let mut gradient = canvas
        .create_radial_gradient(18.0, -15.0, 3.0, 0.0, 0.0, radius)
        .unwrap();
    gradient
        .add_color_stop(0.0, 0.89804, 0.86275, 0.66275, 1.0)
        .unwrap();
    gradient
        .add_color_stop(0.55, 0.78039, 0.74118, 0.54510, 1.0)
        .unwrap();
    gradient
        .add_color_stop(0.8, 0.58039, 0.53333, 0.41569, 1.0)
        .unwrap();
    gradient
        .add_color_stop(1.0, 0.12941, 0.12157, 0.09804, 1.0)
        .unwrap();

    canvas.set_fill_style(Brush::Gradient(gradient));
    canvas.begin_path();
    canvas.arc(0.0, 0.0, radius, 0.0, PI * 2.0, false);
    canvas.fill();

    // atmospheric bands
    canvas.save();
    canvas.begin_path();
    canvas.arc(0.0, 0.0, radius, 0.0, PI * 2.0, false);
    canvas.clip();

    let planet_bands = [
        (-30, 9, (0.78431, 0.73333, 0.56863, 1.0)),
        (-19, 5, (0.66275, 0.60784, 0.46275, 1.0)),
        (-11, 10, (0.84706, 0.80000, 0.63922, 1.0)),
        (1, 7, (0.70588, 0.64314, 0.48235, 1.0)),
        (10, 11, (0.81961, 0.76471, 0.59216, 1.0)),
        (23, 7, (0.66275, 0.60392, 0.44706, 1.0)),
        (30, 5, (0.77255, 0.71373, 0.54510, 1.0)),
    ];

    canvas.set_global_alpha(0.17);
    for (y, h, color) in planet_bands {
        canvas.set_fill_style(color.into());
        canvas.begin_path();
        canvas.rectangle(-radius, y as f32, radius * 2.0, h as f32);
        canvas.fill();
    }

    // strong left-side shadow
    let mut shade = canvas.create_linear_gradient(-radius, 0.0, radius, 0.0);
    shade.add_color_stop(0.0, 0.0, 0.0, 0.0, 0.98).unwrap();
    shade.add_color_stop(0.35, 0.0, 0.0, 0.0, 0.82).unwrap();
    shade.add_color_stop(0.65, 0.0, 0.0, 0.0, 0.18).unwrap();
    shade.add_color_stop(1.0, 0.0, 0.0, 0.0, 0.0).unwrap();

    canvas.set_global_alpha(1.0);
    canvas.set_fill_style(Brush::Gradient(shade));
    canvas.begin_path();
    canvas.rectangle(-radius, -radius, radius * 2.0, radius * 2.0);
    canvas.fill();

    // rings - front
    draw_rings(canvas, true);

    canvas.restore();

    canvas.restore();
}

fn draw_rings<C: Canvas>(canvas: &mut C, front: bool) {
    let radius = 38.0;

    canvas.save();
    canvas.scale(1.0, 0.34);

    let bands = [
        (
            radius * 1.28,
            radius * 1.42,
            (0.31765, 0.29412, 0.23529, 1.0),
        ),
        (
            radius * 1.42,
            radius * 1.60,
            (0.54510, 0.50196, 0.40392, 1.0),
        ),
        (
            radius * 1.60,
            radius * 1.72,
            (0.16078, 0.15294, 0.12157, 1.0),
        ),
        (
            radius * 1.72,
            radius * 2.05,
            (0.65098, 0.60392, 0.48627, 1.0),
        ),
        (
            radius * 2.05,
            radius * 2.12,
            (0.23137, 0.20784, 0.16863, 1.0),
        ),
        (
            radius * 2.12,
            radius * 2.42,
            (0.66275, 0.61569, 0.50196, 1.0),
        ),
        (
            radius * 2.42,
            radius * 2.48,
            (0.31765, 0.28235, 0.22745, 1.0),
        ),
        (
            radius * 2.48,
            radius * 2.65,
            (0.50196, 0.45490, 0.36863, 1.0),
        ),
    ];

    // upper or lower half
    let (start, end) = if front { (-2.5, 0.0) } else { (0.0, PI * 2.0) };
    canvas.begin_path();
    canvas.move_to(0.0, 0.0);
    canvas.arc(0.0, 0.0, 300.0, start, end, false);
    canvas.close_path();
    canvas.clip();

    for (inner, outer, color) in bands {
        canvas.begin_path();
        canvas.ellipse(
            0.0,
            0.0,
            (inner + outer) / 2.0,
            (inner + outer) / 2.0,
            0.0,
            0.0,
            PI * 2.0,
            false,
        );
        canvas.set_stroke_style(color.into());
        canvas.set_line_width(outer - inner);
        canvas.stroke();
    }

    // subtle ring texture
    let mut r = radius * 1.3;
    loop {
        if r >= radius * 2.65 {
            break;
        }

        canvas.begin_path();
        canvas.ellipse(0.0, 0.0, r, r, 0.0, 0.0, PI, false);
        canvas.set_stroke_style((0.11765, 0.09804, 0.07059, 0.12).into());
        canvas.set_line_width(0.6);
        canvas.stroke();

        r += 2.0;
    }

    canvas.restore();
}

fn draw_distant_mountains<C: Canvas>(canvas: &mut C) {
    let mut gradient = canvas.create_linear_gradient(0.0, 280.0, 0.0, 520.0);
    gradient
        .add_color_stop(0.0, 0.14902, 0.19216, 0.29804, 1.0)
        .unwrap();
    gradient
        .add_color_stop(1.0, 0.09020, 0.11765, 0.19608, 1.0)
        .unwrap();

    canvas.set_fill_style(Brush::Gradient(gradient));
    draw_polygon(
        canvas,
        &[
            (0, 440),
            (120, 330),
            (190, 380),
            (280, 270),
            (355, 360),
            (470, 245),
            (560, 360),
            (665, 290),
            (760, 375),
            (880, 255),
            (960, 355),
            (1060, 290),
            (1200, 410),
            (1200, 520),
            (0, 520),
        ],
    );
    canvas.fill();

    // snow caps
    canvas.set_global_alpha(0.35);
    canvas.set_fill_style((0.72157, 0.76863, 0.83922, 1.0).into());

    draw_polygon(
        canvas,
        &[(280, 270), (253, 303), (277, 294), (294, 309), (305, 300)],
    );
    canvas.fill();

    draw_polygon(
        canvas,
        &[(470, 245), (440, 275), (464, 288), (481, 282), (500, 285)],
    );
    canvas.fill();

    draw_polygon(
        canvas,
        &[
            (880, 255),
            (835, 300),
            (860, 292),
            (875, 307),
            (895, 295),
            (916, 300),
        ],
    );
    canvas.fill();

    canvas.set_global_alpha(1.0);
}

fn draw_polygon<C: Canvas>(canvas: &mut C, points: &[(i32, i32)]) {
    canvas.begin_path();

    let mut points = points.iter();
    let Some((x, y)) = points.next() else {
        return;
    };
    canvas.move_to(*x as f32, *y as f32);

    for (x, y) in points {
        canvas.line_to(*x as f32, *y as f32);
    }

    canvas.close_path();
}

fn draw_main_mountain<C: Canvas>(canvas: &mut C) {
    let mut gradient = canvas.create_linear_gradient(0.0, 340.0, 0.0, 620.0);
    gradient
        .add_color_stop(0.0, 0.12549, 0.16863, 0.20784, 1.0)
        .unwrap();
    gradient
        .add_color_stop(1.0, 0.06667, 0.09412, 0.12157, 1.0)
        .unwrap();

    canvas.set_fill_style(Brush::Gradient(gradient));

    canvas.begin_path();
    canvas.move_to(0.0, 530.0);

    canvas.bezier_curve_to(110.0, 470.0, 135.0, 420.0, 220.0, 395.0);

    canvas.bezier_curve_to(285.0, 375.0, 325.0, 320.0, 390.0, 295.0);

    canvas.bezier_curve_to(445.0, 350.0, 470.0, 400.0, 530.0, 410.0);

    canvas.bezier_curve_to(610.0, 425.0, 655.0, 355.0, 720.0, 345.0);

    canvas.bezier_curve_to(790.0, 335.0, 845.0, 410.0, 910.0, 430.0);

    canvas.bezier_curve_to(1000.0, 455.0, 1060.0, 430.0, 1200.0, 470.0);

    canvas.line_to(1200.0, 650.0);
    canvas.line_to(0.0, 650.0);
    canvas.close_path();

    canvas.fill();
}

fn draw_foreground<C: Canvas>(canvas: &mut C) {
    let mut gradient = canvas.create_linear_gradient(0.0, 530.0, 0.0, 760.0);

    gradient
        .add_color_stop(0.0, 0.04706, 0.1, 0.14, 1.0)
        .unwrap();
    gradient
        .add_color_stop(1.0, 0.04706, 0.12, 0.15, 1.0)
        .unwrap();

    canvas.set_fill_style(Brush::Gradient(gradient));

    canvas.begin_path();

    canvas.move_to(0.0, 520.0);

    canvas.bezier_curve_to(260.0, 490.0, 410.0, 535.0, 600.0, 515.0);

    canvas.bezier_curve_to(820.0, 490.0, 980.0, 535.0, 1200.0, 505.0);

    canvas.line_to(1200.0, 760.0);
    canvas.line_to(0.0, 760.0);

    canvas.close_path();
    canvas.fill();
}

fn draw_forest<C: Canvas>(canvas: &mut C) {
    let colors = [
        (0.06275, 0.13196, 0.13588, 1.0),
        (0.07843, 0.12549, 0.12941, 1.0),
        (0.09412, 0.15686, 0.15294, 1.0),
        (0.10588, 0.17255, 0.16078, 1.0),
    ];

    let trees = [
        (820, 500, 1.0),
        (920, 510, 0.9),
        (1020, 500, 0.8),
        (1120, 520, 0.75),
        (720, 555, 0.8),
        (770, 535, 1.1),
        (825, 560, 0.75),
        (875, 545, 1.15),
        (925, 565, 0.8),
        (980, 550, 1.25),
        (1040, 540, 0.85),
        (1090, 560, 1.15),
        (1150, 540, 0.8),
        (690, 605, 0.8),
        (745, 620, 1.1),
        (795, 600, 0.7),
        (845, 625, 1.2),
        (900, 600, 0.8),
        (960, 630, 1.25),
        (1020, 610, 0.85),
        (1060, 635, 1.05),
        (1130, 615, 0.7),
    ];

    for (i, (x, y, scale)) in trees.into_iter().enumerate() {
        let color = colors[i % colors.len()];
        draw_tree(canvas, x as f32, y as f32, scale, color);
    }
}

fn draw_tree<C: Canvas>(canvas: &mut C, x: f32, y: f32, scale: f32, color: (f32, f32, f32, f32)) {
    canvas.save();

    canvas.translate(x, y);
    canvas.scale(scale, scale);

    // trunk
    canvas.set_fill_style((0.22353, 0.17647, 0.17255, 1.0).into());
    canvas.begin_path();
    canvas.rectangle(-5.0, 34.0, 10.0, 34.0);
    canvas.fill();

    // foliage
    canvas.set_fill_style(color.into());

    draw_polygon(
        canvas,
        &[
            (0, -70),
            (-30, -20),
            (-16, -20),
            (-40, 18),
            (-15, 18),
            (-48, 52),
            (48, 52),
            (15, 18),
            (40, 18),
            (16, -20),
            (30, -20),
        ],
    );
    canvas.fill();

    canvas.restore();
}

fn draw_observatory<C: Canvas<Pattern = assets::Pattern>>(canvas: &mut C, assets: &Assets) {
    canvas.save();

    canvas.translate(200.0, 560.0);

    let mut pattern = assets.bricks.clone();
    let scale = 0.1;
    let translate_x = -4.0;
    dcanvas::Pattern::set_transform(&mut pattern, scale, 0.0, 0.0, scale, translate_x, 0.0);

    canvas.set_fill_style(Brush::Pattern(pattern));
    canvas.begin_path();
    canvas.rectangle(0.0, 0.0, 218.0, 108.0);
    canvas.fill();

    canvas.set_fill_style((0.7, 0.7, 0.7, 1.0).into());
    canvas.begin_path();
    canvas.arc(109.0, 0.0, 120.0, -0.05, -PI * 0.5 - 0.15, true);
    canvas.line_to(109.0, 0.0);
    canvas.fill();

    let mut gradient = canvas
        .create_radial_gradient(218.0, -120.0, 0.0, 218.0, -120.0, 200.0)
        .unwrap();
    gradient.add_color_stop(0.0, 0.9, 0.9, 0.9, 1.0).unwrap();
    gradient.add_color_stop(1.0, 0.7, 0.7, 0.7, 1.0).unwrap();
    canvas.set_fill_style(Brush::Gradient(gradient));
    canvas.begin_path();
    canvas.arc(109.0, 0.0, 109.0, 0.0, PI, true);
    canvas.fill();

    canvas.set_stroke_style((0.42, 0.42, 0.45, 1.0).into());
    canvas.set_line_width(11.0);
    canvas.set_line_cap(LineCap::Round);
    canvas.begin_path();
    canvas.arc(109.0, 0.0, 120.0, -0.05, -PI * 0.5 - 0.15, true);
    canvas.stroke();

    canvas.set_stroke_style((0.8, 0.8, 0.8, 1.0).into());
    canvas.set_shadow_color(0.0, 0.0, 0.0, 0.1);
    canvas.set_shadow_offset(-1.0, 0.0);
    canvas.set_line_width(2.0);
    canvas.set_line_cap(LineCap::Butt);

    canvas.begin_path();
    canvas.ellipse(109.0, 0.0, 75.0, 109.0, PI, 0.0, PI, false);
    canvas.stroke();

    canvas.begin_path();
    canvas.ellipse(109.0, 0.0, 27.0, 109.0, PI, 0.0, PI, false);
    canvas.stroke();

    // darkness overlay
    canvas.begin_path();
    canvas.rectangle(0.0, 0.0, 218.0, 108.0);
    canvas.move_to(109.0, 0.0);
    canvas.arc(109.0, 0.0, 114.5, -0.05, -PI * 0.5 - 0.15, true);
    canvas.line_to(109.0, 0.0);
    canvas.arc(109.0, 0.0, 109.0, 0.0, PI, true);
    canvas.line_to(-109.0, 0.0);
    canvas.close_path();
    canvas.clip();

    canvas.set_fill_style((0.01961, 0.03137, 0.08627, 0.5).into());
    canvas.set_shadow_color(0.0, 0.0, 0.0, 0.0);
    canvas.begin_path();
    canvas.rectangle(-10.0, -130.0, 250.0, 250.0);
    canvas.fill();

    canvas.restore();
}

fn draw_overlay<C: Canvas>(canvas: &mut C) {
    // vignette
    let mut gradient = canvas
        .create_radial_gradient(600.0, 380.0, 220.0, 600.0, 380.0, 760.0)
        .unwrap();

    gradient.add_color_stop(0.0, 0.0, 0.0, 0.0, 0.0).unwrap();
    gradient.add_color_stop(1.0, 0.0, 0.0, 0.0, 0.55).unwrap();

    canvas.set_fill_style(Brush::Gradient(gradient));
    canvas.begin_path();
    canvas.rectangle(0.0, 0.0, 1200.0, 760.0);
    canvas.fill();

    // border
    canvas.set_stroke_style((0.82353, 0.86275, 0.88235, 0.18).into());
    canvas.set_line_width(2.0);

    canvas.begin_path();
    canvas.rounded_rectangle(16.0, 16.0, 1200.0 - 32.0, 760.0 - 32.0, 12.0.into());
    canvas.stroke();

    // header label
    canvas.set_fill_style((0.86275, 0.90196, 0.92157, 0.72).into());
    canvas.set_font(Font {
        family: "Inter".to_string(),
        weight: font::Weight::Bold,
        size: 18.0,
        ..Default::default()
    });
    canvas.set_text_alignment(Alignment::Left);
    canvas.set_text_baseline(Baseline::Top);

    canvas.fill_text("OBSERVATORY COMPATIBILITY TEST", 30.0, 29.0);

    draw_compass(canvas);
}

fn draw_compass<C: Canvas>(canvas: &mut C) {
    canvas.save();

    canvas.translate(1100.0, 657.0);

    canvas.set_global_alpha(0.4);

    canvas.set_stroke_style((0.50980, 0.60000, 0.61961, 1.0).into());
    canvas.set_line_width(1.0);
    canvas.set_line_dash(&[4.0, 5.0]);

    draw_circle(canvas, 0.0, 0.0, 48.0);
    canvas.stroke();

    draw_circle(canvas, 0.0, 0.0, 30.0);
    canvas.stroke();

    canvas.set_stroke_style((0.71765, 0.78431, 0.78824, 1.0).into());
    canvas.set_line_dash(&[]);

    canvas.begin_path();
    canvas.move_to(0.0, -55.0);
    canvas.line_to(0.0, 55.0);
    canvas.move_to(-55.0, 0.0);
    canvas.line_to(55.0, 0.0);
    canvas.stroke();

    canvas.set_fill_style((0.84706, 0.72549, 0.43137, 1.0).into());
    draw_polygon(canvas, &[(0, -42), (-5, 0), (0, 8), (5, 0)]);
    canvas.fill();

    canvas.set_fill_style((0.66275, 0.71765, 0.72549, 1.0).into());
    canvas.set_font(Font {
        family: "Inter".to_string(),
        size: 11.0,
        style: font::Style::Normal,
        weight: font::Weight::Number(300),
    });
    canvas.set_text_alignment(Alignment::Center);
    canvas.set_text_baseline(Baseline::Middle);

    canvas.fill_text("N", 0.0, -63.0);
    canvas.fill_text("S", 0.0, 63.0);
    canvas.fill_text("E", 63.0, 0.0);
    canvas.fill_text("W", -63.0, 0.0);

    canvas.restore();
}
