//! Mankato's teaching greenhouse. The twin copper ribs, sprout plaque and
//! west porch follow the classic conservatory. Everything sits on the four
//! wall blocks, including the flower boxes either side of the entrance.

use bevy::prelude::{Vec2, Vec3};

use super::super::{mark_authored_rect, minnesota_gardens};
use super::{
    COPPER, CREAM, Facade, GOLD, GridGeometry, IRON, OXIDE, Paint, SPRUCE, STONE, Structure,
    TIMBER, TerrainMeshData, northstar,
};
use crate::city_lights;

const GLASS: Paint = [0.059, 0.36, 0.39];
const SKY: Paint = [0.28, 0.76, 0.73];
const LEAF: Paint = [0.48, 0.86, 0.19];
const SNOW:Paint=[0.83,0.91,0.98];

pub(super) fn append(
    mesh: &mut TerrainMeshData,
    grid: &GridGeometry,
    site: Facade,
    paintings: &mut northstar::Paintings,
) {
    let (west, _, _, _) = grid.bounds(site.left, site.top);
    let bottom = site.top + site.height - 1;
    let (x, _, z, south) = grid.bounds(site.left + site.door + 1, bottom);
    let snowy=crate::minnesota::snow_at(mesh.snow_ground,"MnMankato",[31.,55.])>=0.5;
    let start = mesh.solid.positions.len();
    let paint = paintings.surface.positions.len();
    let mut house = Structure {
        surface: &mut mesh.solid,
        grid,
        west,
        south,
    };
    house.block([0.14, 7.86], [0., 0.56], [1., 7.85], TIMBER);
    house.block([0.08, 7.92], [0.56, 0.74], [0.94, 7.9], CREAM);
    house.block([0.15, 7.85], [0.74, 3.55], [1., 7.85], GLASS);
    for x in [0.16, 1.9, 4., 5.95, 7.84] {
        house.block([x - 0.07, x + 0.07], [0.73, 3.58], [0.88, 1.07], COPPER);
    }
    for x in [0.12, 7.88] {
        for d in [1.12, 2.8, 4.45, 6.1, 7.75] {
            house.block(
                [x - 0.07, x + 0.07],
                [0.72, 3.6],
                [d - 0.05, d + 0.05],
                COPPER,
            );
        }
    }
    for y in [2.38, 3.47] {
        house.block([0.08, 7.92], [y, y + 0.09], [0.89, 7.91], SPRUCE);
    }
    for left in [0.08, 4.] {
        roof(&mut house, left,snowy);
    }

    // Keep the entrance's actual four glyphs in the reveal group. The two
    // posts and their lanterns flank the paired door cells without covering them.
    let center = site.door as f32 + 1.;
    house.trade_sign(
        &mut paintings.surface,
        [site.left + site.door, bottom - 1],
        [center - 1., center + 1.],
        [0., 2.7],
        0.81,
    );
    porch(&mut house, center, start);
    for (x, tint) in [
        (0.88, [0.82, 0.33, 0.77, 1.]),
        (5.1, [1., 0.60, 0.04, 1.]),
        (6.95, [1., 0.84, 0.21, 1.]),
    ] {
        house.block([x - 0.57, x + 0.57], [0., 0.49], [0.17, 0.86], OXIDE);
        house.block([x - 0.61, x + 0.61], [0.49, 0.59], [0.12, 0.9], CREAM);
        house.block([x - 0.52, x + 0.52], [0.59, 0.62], [0.16, 0.85], TIMBER);
        let unit = grid.tile_height;
        let root = Vec3::new(west + x * grid.tile_width, 0.62 * unit, south - 0.51 * unit);
        minnesota_gardens::perennial(house.surface, root, 0.88 * unit, x, tint);
    }
    paintings.link_reveal(mesh, start, paint, Vec2::new(x, z));
    mark_authored_rect(
        mesh,
        grid,
        [site.left, site.top, site.width, site.height],
        "northstar/street-front",
    );
}

// The varying pane colours follow the slope of the vault. Recessed end
// panes leave room for the two copper hoops and the narrow ridge vent.
fn roof(house: &mut Structure<'_>, left: f32,snowy:bool) {
    let profile = [3.55, 4.47, 4.94, 5.14, 4.94, 4.47, 3.55];
    let pane = [
        GLASS,
        SKY,
        [0.60, 0.91, 0.84],
        SKY,
        GLASS,
        [0.045, 0.21, 0.27],
    ];
    for (i, window) in profile.windows(2).enumerate() {
        let (lo, hi) = (window[0], window[1]);
        let a = left + i as f32 * (3.92 / 6.);
        let b = left + (i + 1) as f32 * (3.92 / 6.);
        house.panel(
            [[a, lo, 0.84], [b, hi, 0.84], [b, hi, 7.94], [a, lo, 7.94]],
            pane[i],
        );
        let front = [
            [a, 3.47, 0.87],
            [b, 3.47, 0.87],
            [b, hi, 0.87],
            [a, lo, 0.87],
        ];
        house.panel(front, GLASS);
        let mut rear = front.map(|[x, y, _]| [x, y, 7.89]);
        rear.reverse();
        house.panel(rear, SPRUCE);
        for d in [0.81, 2.56, 4.31, 6.06, 7.81] {
            house.panel(
                [
                    [a, lo + 0.04, d],
                    [b, hi + 0.04, d],
                    [b, hi + 0.04, d + 0.12],
                    [a, lo + 0.04, d + 0.12],
                ],
                COPPER,
            );
            if snowy&&(1..5).contains(&i) {
                // Thin frost along the upper copper rib only; leave its
                // narrow edge and every underlying glass pane exposed.
                house.panel([[a+0.025,lo+0.085,d+0.022],
                    [b-0.025,hi+0.085,d+0.022],
                    [b-0.025,hi+0.085,d+0.096],
                    [a+0.025,lo+0.085,d+0.096]],SNOW);
            }
        }
        house.panel(
            [
                [a, lo - 0.07, 0.81],
                [b, hi - 0.07, 0.81],
                [b, hi + 0.04, 0.81],
                [a, lo + 0.04, 0.81],
            ],
            CREAM,
        );
    }
    house.block(
        [left + 1.89, left + 2.03],
        [3.49, 5.1],
        [0.79, 0.90],
        COPPER,
    );
    house.block([left + 1.84, left + 2.08], [5.11, 5.24], [0.8, 7.93], STONE);
    if snowy {
        house.block([left+1.87,left+2.05],[5.24,5.30],[0.84,7.89],SNOW);
    }
}

fn porch(house: &mut Structure<'_>, center: f32, start: usize) {
    for x in [center - 1.23, center + 1.23] {
        house.block([x - 0.11, x + 0.11], [0., 2.75], [0.36, 1.08], SPRUCE);
        house.block([x - 0.17, x + 0.17], [0., 0.48], [0.28, 0.94], STONE);
        let first = house.surface.positions.len();
        house.block([x - 0.13, x + 0.13], [2.05, 2.46], [0.12, 0.38], GOLD);
        city_lights::mark_window(
            house.surface,
            first..house.surface.positions.len(),
            start,
            false,
        );
        house.block([x - 0.18, x + 0.18], [2.45, 2.54], [0.09, 0.43], IRON);
    }
    house.block(
        [center - 1.47, center + 1.47],
        [2.69, 2.84],
        [0.07, 1.06],
        CREAM,
    );
    for side in [-1., 1.] {
        let edge = center + side * 1.48;
        let mut plane = [
            [edge, 2.84, 0.06],
            [center, 3.72, 0.06],
            [center, 3.72, 1.12],
            [edge, 2.84, 1.12],
        ];
        if side > 0. {
            plane.reverse();
        }
        house.panel(plane, COPPER);
    }
    house.block(
        [center - 0.62, center + 0.62],
        [2.84, 3.32],
        [0.13, 1.04],
        SPRUCE,
    );
    house.block(
        [center - 0.05, center + 0.05],
        [2.88, 3.19],
        [0.07, 0.17],
        LEAF,
    );
    for dx in [-0.25, 0.25] {
        house.block(
            [center + dx - 0.18, center + dx + 0.18],
            [3.08, 3.25],
            [0.07, 0.17],
            LEAF,
        );
    }
}


#[cfg(test)]mod tests{
    use super::*;
    use crate::mesh::SurfaceMeshData;
    #[test]
    fn winter_glasshouse_frost_covers_only_existing_upper_ribs_and_ridge(){
        let grid=GridGeometry{width:8,height:8,tile_width:1.,tile_height:1.,origin_x:0.,origin_z:0.};
        let draw=|winter|{let mut solid=SurfaceMeshData::default();
            let mut h=Structure{surface:&mut solid,grid:&grid,west:0.,south:0.};
            for left in [0.08,4.]{roof(&mut h,left,winter);}solid};
        let a=draw(false);let b=draw(true);
        assert!(b.positions.len()>a.positions.len()+100);
        let mut next=0;
        for (q,c) in b.positions.iter().zip(&b.colors){
            if a.positions.get(next)==Some(q)&&a.colors.get(next)==Some(c){next+=1;}
            else {assert!(q[1]>4.40&&q[0]>0.08&&q[0]<7.92&&q[2]<0.&&q[2]>-8.);
                assert!([1.,0.88,0.74,0.80,0.91,0.60].into_iter().any(|shade|
                    (0..3).all(|i|(c[i]-SNOW[i]*shade).abs()<1e-5)));}
        }
        assert_eq!(next,a.positions.len(),"all glazing preserved");
    }
}
