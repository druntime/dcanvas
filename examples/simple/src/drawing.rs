use dcanvas::Canvas;

pub fn render<C: Canvas>(canvas: &mut C) {
    canvas.clear();

    draw_sky(canvas);
}

fn draw_sky<C: Canvas>(canvas: &mut C) {
    let gradient = canvas.create_linear_gradient(0, 0, 0, canvas.height());

    gradient.addColorStop(0, "#070b20");
    gradient.addColorStop(.35, "#111b42");
    gradient.addColorStop(.65, "#293b62");
    gradient.addColorStop(1, "#8a7180");

    ctx.fillStyle = gradient;
    ctx.fillRect(0, 0, W, H);

    // subtle atmospheric glow near horizon
    const glow = ctx.createRadialGradient(
        W * .52, H * .66, 20,
        W * .52, H * .66, 420
    );

    glow.addColorStop(0, "rgba(255,190,130,.22)");
    glow.addColorStop(1, "rgba(255,190,130,0)");

    ctx.fillStyle = glow;
    ctx.fillRect(0, 0, W, H);
}
