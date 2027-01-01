use super::{
    GOLD, HONEY, IRON, JADE, Kit, MILK, NAVY, OAK, PAPER, Paint, RED, SKY, WALNUT, furniture,
};

// Spokes, stays, tubes and handlebars in the plane of the wall.
pub(in crate::mesh::northstar_room_relief) fn tube(
    k: &mut Kit<'_>, [x, y]: [f32; 2], [a, b]: [f32; 2], z: f32, r: f32, c: Paint,
) {
    let len = (a - x).hypot(b - y);
    let (u, v) = ((b - y) * r / len, (x - a) * r / len);
    let p = [
        [x + u, y + v, z],
        [a + u, b + v, z],
        [a - u, b - v, z],
        [x - u, y - v, z],
    ];
    k.face(p, c);
    for i in 0..4 {
        let j = (i + 1) % 4;
        let back = |[x, y, d]: [f32; 3]| [x, y, d - 2. * r];
        k.face([p[j], p[i], back(p[i]), back(p[j])], c);
    }
}

pub(in crate::mesh::northstar_room_relief) fn bicycle(k: &mut Kit<'_>) {
    for x in [2., 58.] {
        k.block([x, x + 3., 0., 24., 1., 4.], WALNUT);
        k.block([x - 1., x + 4., 0., 1., 1., 14.], OAK);
    }
    k.block([1., 62., 1., 25., 2., 4.], OAK);
    for y in [2., 8., 14., 20., 25.] {
        k.block([1., 62., y, y + 0.6, 4., 4.6], HONEY);
    }
    for x in [15., 48.] {
        let point = |i: usize, r: f32| {
            let angle = i as f32 * std::f32::consts::TAU / 32.;
            [x + angle.cos() * r, 11. + angle.sin() * r]
        };
        for i in 0..32 {
            tube(k, point(i, 8.8), point(i + 1, 8.8), 10., 1.05, IRON);
            tube(k, point(i, 7.7), point(i + 1, 7.7), 10.1, 0.32, MILK);
            if i % 2 == 0 {
                tube(k, [x, 11.], point(i, 7.7), 9.5, 0.16, SKY);
            }
        }
        k.block([x - 1., x + 1., 10., 12., 8., 11.], GOLD);
    }
    for (a, b) in [
        ([15., 11.], [26., 20.]),
        ([15., 11.], [31., 10.]),
        ([26., 20.], [31., 10.]),
        ([26., 20.], [42., 20.]),
        ([31., 10.], [42., 20.]),
        ([41., 23.], [48., 11.]),
    ] {
        tube(k, a, b, 11.4, 0.8, RED);
    }
    tube(k, [24., 23.], [26., 20.], 11.3, 0.6, MILK);
    k.block([20., 28., 22.2, 23.9, 8., 12.], IRON);
    k.block([40., 47., 22.3, 23.5, 8., 11.6], MILK);
    k.block([45., 48., 21.8, 23.7, 8., 11.9], IRON);
    tube(k, [29., 7.], [33., 13.], 12., 0.45, IRON);
    k.block([29.7, 32.3, 8.7, 11.3, 11.2, 12.6], GOLD);
    k.block([27., 31., 6.7, 7.7, 11.5, 13.], IRON);
    // Hooks support the frame on the cedar rack.
    for x in [27., 39.] {
        k.block([x, x + 1., 18.1, 19.2, 4., 12.], GOLD);
    }
}

pub(in crate::mesh::northstar_room_relief) fn pump(k: &mut Kit<'_>) {
    k.block([1., 15., 0., 4., 0.6, 13.], NAVY);
    k.block([1., 15., 4., 4.7, 0.6, 13.], HONEY);
    k.ring(
        [7., 23.],
        &[
            (5., 0., IRON),
            (5., 1.5, GOLD),
            (1.7, 1.5, RED),
            (1.7, 14., GOLD),
            (0.7, 14., MILK),
            (0.7, 19., IRON),
        ],
    );
    k.block([1., 13., 18., 20., 21.6, 24.4], IRON);
    for (a, b) in [
        ([7., 2.], [13., 4.]),
        ([13., 4.], [13., 13.]),
        ([13., 13.], [10., 15.]),
    ] {
        tube(k, a, b, 23., 0.56, IRON);
    }
}

pub(super) fn repair(k: &mut Kit<'_>) {
    furniture::bench(k, 32., JADE);
    k.ring(
        [12., 12.],
        &[
            (7., 9., IRON),
            (7., 10.6, IRON),
            (5.4, 10.6, MILK),
            (5., 10.45, IRON),
            (5., 9., IRON),
        ],
    );
    for i in 0..6 {
        let a = i as f32 * std::f32::consts::FRAC_PI_6;
        let (dx, dz) = (5. * a.cos(), 5. * a.sin());
        k.face(
            [
                [12. - dx - 0.12, 9.7, 12. - dz],
                [12. - dx + 0.12, 9.7, 12. - dz],
                [12. + dx + 0.12, 9.7, 12. + dz],
                [12. + dx - 0.12, 9.7, 12. + dz],
            ],
            MILK,
        );
    }
    k.ring(
        [12., 12.],
        &[(1.2, 9., GOLD), (1.2, 11., PAPER), (0., 11., PAPER)],
    );
    for x in [22., 26.] {
        k.block([x, x + 1., 9., 10., 5., 15.], MILK);
        k.block([x - 0.4, x + 1.4, 8.9, 10.4, 11., 17.], GOLD);
        k.ring(
            [x + 0.5, 5.],
            &[
                (1.75, 9., MILK),
                (1.75, 10., MILK),
                (0.9, 10., IRON),
                (0., 10., IRON),
            ],
        );
    }
    k.block([6., 26., 8.9, 12.5, 21., 28.], RED);
    k.block([6., 26., 10.9, 11.3, 20.8, 28.2], WALNUT);
    k.block([13., 19., 12.5, 13.5, 23.5, 25.5], IRON);
    for x in [9., 21.] {
        k.block([x, x + 2., 10., 12., 20.7, 21.], GOLD);
    }
}
