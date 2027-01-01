use super::{GOLD, HONEY, IRON, JADE, Kit, LILAC, MILK, NAVY, OAK, PAPER, Paint, RED, SKY, WALNUT};

fn sideboard(k: &mut Kit<'_>, w: f32, c: Paint) {
    k.block([0.8, w - 0.8, 0., 1., 1., 14.], WALNUT);
    k.block([1., w - 1., 1., 8., 1.5, 13.8], OAK);
    k.block([0.4, w - 0.4, 8., 8.8, 1., 14.6], HONEY);
    for i in 0..(w / 16.) as i32 {
        let a = 2. + i as f32 * 16.;
        for y in [1.5, 4.8] {
            k.block([a, a + 12., y, y + 2.8, 13.8, 14.], c);
            k.block([a + 4.8, a + 7.2, y + 1.3, y + 1.8, 14., 14.6], GOLD);
        }
    }
}

pub(super) fn bench(k: &mut Kit<'_>, length: f32, cloth: Paint) {
    for x in [2., 28.] {
        for z in [1.5, length - 3.5] {
            k.block([x, x + 2., 0., 7.8, z, z + 2.], WALNUT);
            k.block([x - 0.15, x + 2.15, 0.6, 1.3, z - 0.15, z + 2.15], HONEY);
        }
    }
    k.block([2., 30., 5.7, 8., 1.5, length - 1.5], OAK);
    k.block([0.7, 31.3, 7.8, 8.7, 0.5, length - 0.5], HONEY);
    k.block([2., 30., 8.7, 8.82, 1.4, length - 1.4], cloth);
    for x in [3., 28.5] {
        k.block([x, x + 0.5, 8.82, 8.9, 1.4, length - 1.4], PAPER);
    }
}

fn flowers(k: &mut Kit<'_>, x: f32, y: f32, z: f32, color: Paint) {
    k.ring(
        [x, z],
        &[
            (2.4, y, OAK),
            (3.2, y + 3.6, HONEY),
            (3.4, y + 4., OAK),
            (3.4, y + 4.5, WALNUT),
            (0., y + 4.5, WALNUT),
        ],
    );
    for i in 0..9 {
        let a = i as f32 * 2.4;
        let point = |radius: f32, h: f32, offset: f32| {
            [
                x + a.cos() * radius - a.sin() * offset,
                y + h,
                z + a.sin() * radius + a.cos() * offset,
            ]
        };
        let h = 6. + (i % 3) as f32 * 1.1;
        let leaf = [
            point(0., 4., 0.),
            point(3., h, 1.55),
            point(5., h - 0.6, 0.),
            point(3., h, -1.55),
        ];
        k.face(
            leaf,
            if i % 2 == 0 {
                JADE
            } else {
                [0.26, 0.49, 0.085]
            },
        );
        if i % 2 == 0 {
            let [a, b, d] = point(2.2, h + 0.3, 0.);
            k.ring(
                [a, d],
                &[
                    (0.4, b - 1., JADE),
                    (1.3, b - 0.25, color),
                    (0.95, b + 0.4, GOLD),
                    (0., b + 0.6, GOLD),
                ],
            );
        }
    }
}

pub(super) fn garden(k: &mut Kit<'_>) {
    sideboard(k, 32., JADE);
    for (x, c) in [(6., GOLD), (16., MILK), (26., LILAC)] {
        flowers(k, x, 8.8, 7.5, c);
    }
}

pub(super) fn fern(k: &mut Kit<'_>) {
    sideboard(k, 16., JADE);
    flowers(k, 8., 8.8, 7.5, MILK);
    flowers(k, 8., 0., 23., GOLD);
}

pub(super) fn pantry(k: &mut Kit<'_>) {
    sideboard(k, 32., JADE);
    for (i, c) in [RED, HONEY, JADE, SKY].into_iter().enumerate() {
        let x = 4.8 + 5.3 * i as f32;
        k.ring(
            [x, 6.],
            &[
                (1.85, 8.8, c),
                (2.2, 9.3, c),
                (2.2, 12., PAPER),
                (2.2, 13.1, c),
                (1.85, 13.6, WALNUT),
                (2., 14., GOLD),
                (0., 14., GOLD),
            ],
        );
    }
    for i in 0..4 {
        let y = 8.8 + 0.48 * i as f32;
        k.ring(
            [25., 10.],
            &[(3., y, SKY), (3.5, y + 0.48, MILK), (0., y + 0.48, MILK)],
        );
    }
}

pub(super) fn manuals(k: &mut Kit<'_>) {
    sideboard(k, 32., NAVY);
    for i in 0..8 {
        let x = 3. + 2. * i as f32;
        let h = 14.8 + (i % 3) as f32;
        k.block(
            [x, x + 1.9, 8.8, h, 2., 8.],
            [RED, NAVY, JADE, HONEY][i % 4],
        );
        k.block([x + 0.3, x + 1.6, 9.6, 10.3, 8., 8.1], GOLD);
        k.block([x + 0.3, x + 1.6, h, h + 0.05, 2.3, 7.6], PAPER);
    }
    flowers(k, 25., 8.8, 7., RED);
}

pub(super) fn blankets(k: &mut Kit<'_>) {
    manuals(k);
    sideboard_at(k, 16.);
    sideboard_at(k, 32.);
    for (j, c) in [JADE, PAPER, RED].into_iter().enumerate() {
        let y = 8.8 + 1.35 * j as f32;
        k.block([12., 29., y, y + 1.35, 20., 30.], c);
        k.block([14., 15., y, y + 1.38, 19.99, 30.02], HONEY);
    }
    // Folded hem, brass hanging loop and tassels.
    k.block([15., 28., 8.8, 9.4, 34., 46.8], RED);
    k.block([15., 28., 2., 9.4, 46.4, 47.], RED);
    for x in [16., 17.5, 25., 26.5] {
        k.block([x, x + 0.5, 2., 9.5, 34., 47.1], PAPER);
    }
    for i in 0..9 {
        let x = 15. + 1.5 * i as f32;
        k.block([x, x + 0.6, 1., 2.3, 46.8, 47.1], PAPER);
    }
    k.block([20., 23., 9.4, 10., 36., 38.], GOLD);
    flowers(k, 7., 8.8, 39., MILK);
}

fn sideboard_at(k: &mut Kit<'_>, z: f32) {
    let origin = k.origin;
    k.origin[1] += k.scale[2] * z;
    sideboard(k, 32., JADE);
    k.origin = origin;
}

pub(super) fn lunch(k: &mut Kit<'_>) {
    bench(k, 16., PAPER);
    for i in 0..6 {
        let x = 5. + 4. * i as f32;
        k.block([x, x + 1., 8.82, 8.9, 1.5, 14.5], [0.88, 0.29, 0.16]);
    }
    for (x, color) in [(9., RED), (23., JADE)] {
        k.block([x - 4.8, x + 4.8, 8.9, 12., 4., 12.], color);
        k.block([x - 5., x + 5., 12., 12.5, 3.8, 12.2], PAPER);
        k.block([x - 4.85, x + 4.85, 12.5, 13.5, 4., 12.], color);
        for dx in [-2.5, 2.] {
            k.block([x + dx, x + dx + 0.5, 13.5, 15.6, 7.5, 8.5], WALNUT);
        }
        k.block([x - 2.5, x + 2.5, 15.6, 16.2, 7.5, 8.5], HONEY);
        k.block([x - 1., x + 1., 11.3, 12.9, 12.2, 12.5], GOLD);
        k.block([x - 2., x + 2., 9.6, 10.7, 12., 12.18], PAPER);
    }
}

pub(super) fn stairs(k: &mut Kit<'_>) {
    // A single dark opening with four oak treads, flush with the bookcase.
    k.block([0., 16., 0., 12., 0., 16.], OAK);
    k.block([0., 16., 12., 12.6, 0., 16.], HONEY);
    k.block([0.5, 15.5, 0., 11.5, 16., 16.2], IRON);
    k.block([0., 16., 0., 0.3, 16., 32.], IRON);
    for i in 0..4 {
        let inset = 2. - i as f32 * 0.5;
        let z = 16. + i as f32 * 4.;
        let h = (4 - i) as f32 * 2.;
        k.block([inset, 16. - inset, 0., h, z, z + 4.], WALNUT);
        k.block([inset, 16. - inset, h, h + 0.45, z, z + 4.], HONEY);
    }
}

pub(super) fn bed(k: &mut Kit<'_>, c: Paint) {
    k.block([0.7, 15.3, 0., 3.5, 0.6, 31.4], WALNUT);
    k.block([0.5, 15.5, 0., 10., 0.5, 1.6], OAK);
    k.block([0.4, 15.6, 9.6, 10.5, 0.4, 1.7], HONEY);
    k.block([0.7, 15.3, 3.5, 5., 1.65, 30.], PAPER);
    k.block([2., 14., 5., 6.3, 2.3, 8.5], MILK);
    k.block([0.45, 15.55, 4., 5.7, 10., 30.], c);
    k.block([0.5, 15.5, 5.7, 6., 10., 12.], PAPER);
    for i in 0..4 {
        for j in 0..5 {
            let (x, z) = (1. + 3.5 * i as f32, 12. + 3.5 * j as f32);
            if (i + j) % 2 == 0 {
                k.block([x, x + 3.45, 5.7, 5.82, z, z + 3.45], PAPER);
            }
            k.block([x + 1.35, x + 2.1, 5.82, 5.89, z + 1.35, z + 2.1], HONEY);
        }
    }
    k.block([0.4, 15.6, 3.4, 6.5, 30., 31.6], OAK);
    k.block([0.25, 15.75, 6.5, 7., 29.8, 31.8], HONEY);
}

pub(super) fn reading_light(k: &mut Kit<'_>) {
    sideboard(k, 16., NAVY);
    k.ring(
        [7., 6.],
        &[
            (3., 8.8, WALNUT),
            (3., 9.6, GOLD),
            (0.6, 9.8, GOLD),
            (0.6, 15., PAPER),
            (4.8, 15., HONEY),
            (4.8, 15.5, PAPER),
            (2.8, 20., GOLD),
            (0., 20., GOLD),
        ],
    );
    k.block([7., 14., 8.8, 9.6, 9., 13.], RED);
    k.block([7.3, 13.7, 9., 9.45, 13., 13.1], PAPER);
}

pub(super) fn hearth(k: &mut Kit<'_>) {
    k.block([1., 31., 0., 2., 0.6, 29.], WALNUT);
    k.block([2., 30., 2., 17., 2., 18.], IRON);
    for i in 0..5 {
        let y = 2. + i as f32 * 3.;
        for x in [1., 24.] {
            k.block(
                [x, x + 7., y, y + 2.9, 0.5, 22.],
                if i % 2 == 0 { OAK } else { WALNUT },
            );
            k.block([x, x + 7., y + 2.9, y + 3., 0.5, 22.], HONEY);
        }
    }
    k.block([0.4, 31.6, 17., 18.5, 0.4, 23.], HONEY);
    for (x, h) in [(11., 10.), (16., 14.), (21., 11.)] {
        k.ring([x, 21.], &[(2.4, 2., RED), (2.9, 5., GOLD), (0., h, GOLD)]);
        k.ring(
            [x, 23.],
            &[(1.4, 2., GOLD), (1.65, 4., PAPER), (0., h * 0.6, PAPER)],
        );
    }
    flowers(k, 7., 18.5, 15., PAPER);
    flowers(k, 24., 18.5, 15., LILAC);
}

pub(super) fn porcelain(k: &mut Kit<'_>) {
    bench(k, 32., JADE);
    k.block([4., 28., 8.85, 9.3, 3., 28.], WALNUT);
    k.block([4.5, 27.5, 9.3, 9.48, 3.5, 27.5], HONEY);
    let first = k.mesh.solid.positions.len();
    k.ring(
        [15., 11.],
        &[
            (3.8, 9.48, SKY),
            (5.7, 11., MILK),
            (6.2, 13., NAVY),
            (6.2, 14., MILK),
            (5.4, 16., MILK),
            (3.6, 17.5, NAVY),
            (4., 18., SKY),
            (1.2, 19., GOLD),
            (1.2, 20., GOLD),
            (0., 20., GOLD),
        ],
    );
    for i in 0..6 {
        let x = 4. + i as f32;
        let y = 17. - i as f32 * 0.8;
        k.block([x, x + 1.2, y - 1., y + 1., 10., 12.], MILK);
    }
    for (a, b) in [(12., 13.), (16., 17.)] {
        k.block([19., 24., a, b, 10., 12.], NAVY);
    }
    k.block([23., 24., 13., 16., 10., 12.], SKY);
    for x in [9., 22.] {
        k.ring(
            [x, 22.],
            &[
                (3.6, 9.48, MILK),
                (4., 9.85, SKY),
                (1.8, 9.86, MILK),
                (2.6, 12.8, NAVY),
                (2.6, 13.35, PAPER),
                (2.1, 13.35, OAK),
                (0., 13.15, OAK),
            ],
        );
        k.block([x + 2., x + 3.6, 11., 12.5, 21.5, 22.5], MILK);
    }
    // Scale the service around its contact with the tray.
    let pivot = k.point([16., 9.48, 15.5]);
    for vertex in &mut k.mesh.solid.positions[first..] {
        for (coord, center) in vertex.iter_mut().zip(pivot) {
            *coord = center + (*coord - center) * 0.71;
        }
    }
}
