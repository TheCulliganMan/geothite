//! Bemidji's lakeside logging memorial: a carved woodsman, real timber
//! sled and shared stone platform. Painted as a three-quarter outdoor
//! monument at native field resolution, not a giant walking sprite.

use super::super::{
    BEAM, BERRY, BRASS, CEDAR, EAVE, GOLD, ICE, IVORY, LAKE, LIGHT, LINE, LIT, PORCH, SLATE, SNOW,
    Sprite, STONE, TRIM, WALL,
};

impl Sprite {
    fn exhibit_face(&mut self, points:&[(i32,i32)], color:u32, outline:bool) {
        let xs=points.iter().map(|p|p.0); let ys=points.iter().map(|p|p.1);
        for y in ys.clone().min().unwrap()..=ys.max().unwrap() {
            for x in xs.clone().min().unwrap()..=xs.clone().max().unwrap() {
                let mut inside=true; let mut sign=0;
                for (&a,&b) in points.iter().zip(points.iter().cycle().skip(1)) {
                    let cross=(b.0-a.0)*(y-a.1)-(b.1-a.1)*(x-a.0);
                    if cross!=0 && sign!=0 && cross.signum()!=sign {inside=false;break;}
                    if cross!=0 {sign=cross.signum();}
                }
                if inside {self.dot(x,y,color);}
            }
        }
        if outline {
            for (&a,&b) in points.iter().zip(points.iter().cycle().skip(1)) {self.girder(a,b,LINE);}
        }
    }

    // Elliptical log end in the same oblique plane as its bark. The ends
    // differ slightly in ring centers/size, like cut timber, not coins.
    fn exhibit_log(&mut self,x:i32,y:i32,phase:i32,upper:bool) {
        let r=5+phase.rem_euclid(2);
        self.exhibit_face(&[(x-r,y-1),(x+13-r,y-15),(x+13+r,y-14),(x+r,y)],CEDAR[2],true);
        self.exhibit_face(&[(x+r,y),(x+13+r,y-14),(x+13+r,y-7),(x+r,y+5)],CEDAR[1],true);
        self.girder((x-r+2,y-3),(x+13-r+2,y-14),CEDAR[4]);
        for j in 0..2 {
            self.girder((x+1+j*2,y-2+j),(x+13+j*2,y-14+j),CEDAR[1]);
        }
        if self.snow && upper {
            self.exhibit_face(&[(x-r+1,y-3),(x+13-r+1,y-15),(x+13+r-2,y-13),(x+r-2,y-1)],SNOW,false);
            self.girder((x+r-1,y-1),(x+13+r-1,y-12),ICE);
        }
        for dy in -5i32..=5 {for dx in -r..=r {
            let q=100*(dx*dx*25+dy*dy*r*r)/(25*r*r);
            if q>100 {continue;}
            self.dot(x+dx,y+dy,if q>74 {LINE} else if q>52 {CEDAR[1]}
                else if q>33 {CEDAR[3]} else if q>20 {CEDAR[2]}
                else if q>7 {IVORY[2]} else {CEDAR[1]});
        }}
        self.dot(x-1+phase.rem_euclid(2),y-1,CEDAR[3]);
    }

    pub(super) fn logging_exhibit(&mut self) {
        // Real stone platform, with rear/top/front/side faces and a quiet
        // inset plaque. Summer stone remains stone; snow rests on top.
        self.depth=WALL;
        self.exhibit_face(&[(3,76),(15,63),(125,63),(125,77),(113,89),(3,89)],STONE[2],true);
        self.exhibit_face(&[(3,76),(15,63),(125,63),(113,76)],
            if self.snow {SNOW} else {STONE[3]},true);
        self.exhibit_face(&[(113,76),(125,63),(125,77),(113,89)],STONE[1],true);
        self.exhibit_face(&[(3,76),(113,76),(113,89),(3,89)],STONE[2],true);
        self.girder((5,77),(111,77),if self.snow {ICE} else {STONE[4]});
        self.girder((6,85),(111,85),STONE[1]);
        for x in [15,40,65,90] {self.girder((x,79),(x,84),STONE[1]);}
        self.girder((115,78),(123,70),STONE[2]);
        self.rect(48,79,27,7,LINE);
        self.rect(49,80,25,5,BRASS);
        self.courses(52,81,19,&[LIGHT,BRASS,BEAM]);
        // Iron runners and exposed frame under the sled. The second runner
        // lies to its rear, visibly displaced in the overhead plane.
        self.depth=TRIM;
        for (x,y) in [(10,64),(18,54)] {
            self.exhibit_face(&[(x-4,y-5),(x+49,y+1),(x+56,y-5),(x+56,y-1),(x+49,y+6),(x,y)],SLATE[1],true);
            self.girder((x-2,y-4),(x+49,y+3),SLATE[4]);
        }
        self.exhibit_face(&[(8,58),(20,45),(73,50),(61,65)],CEDAR[3],true);
        self.exhibit_face(&[(8,58),(61,65),(61,71),(8,64)],CEDAR[1],true);
        self.exhibit_face(&[(61,65),(73,50),(73,56),(61,71)],BEAM,true);
        for x in [14,32,50] {self.girder((x,59+(x-14)/9),(x,63+(x-14)/9),CEDAR[4]);}
        self.depth=EAVE;
        // All twelve original log ends retained in three genuinely stacked
        // courses. Bark runs backwards over real top surfaces.
        for (row,count,start,y) in [(0,5,15,59),(1,4,21,48),(2,3,27,37)] {
            for j in 0..count {self.exhibit_log(start+j*10,y+j/2,row+j,row==2);}
        }
        for (x,y) in [(13,62),(61,67)] {
            self.girder((x,y),(x+9,y-37),LINE);
            self.girder((x+1,y-1),(x+10,y-37),CEDAR[3]);
            self.rect(x-1,y-4,4,2,GOLD);
        }
        // Sculpture stands to the right; the original lantern remains part
        // of the memorial instead of floating on top of the adjacent logs.
        self.depth=TRIM;
        self.carved_woodsman();
        self.depth=PORCH;
        self.rect(71,43,7,10,LINE);
        self.rect(72,44,5,7,BRASS|LIT);
        self.dot(74,45,LIGHT|LIT);
        self.courses(70,52,9,&[LINE,BRASS,LINE]);
    }

    fn carved_woodsman(&mut self) {
        // Elevated stone pedestal underneath separate fore/aft boots.
        self.exhibit_face(&[(80,69),(87,62),(120,62),(113,70)],if self.snow {SNOW}else{STONE[3]},true);
        self.exhibit_face(&[(80,69),(113,70),(113,76),(80,75)],STONE[1],true);
        self.exhibit_face(&[(113,70),(120,62),(120,68),(113,76)],STONE[0],true);
        // Angled stance, two carved legs and boot tops rather than a row of
        // square columns. Far leg is thinner and partly behind near leg.
        self.exhibit_face(&[(103,49),(113,48),(113,64),(108,68),(102,64)],LAKE[1],true);
        self.exhibit_face(&[(102,64),(112,63),(118,67),(112,70),(101,69)],CEDAR[1],true);
        self.girder((105,64),(112,64),CEDAR[3]);
        self.exhibit_face(&[(85,48),(99,49),(97,65),(90,69),(84,64)],LAKE[2],true);
        self.exhibit_face(&[(86,62),(97,63),(99,69),(94,72),(82,71),(81,68)],CEDAR[1],true);
        self.girder((84,65),(94,65),CEDAR[3]);
        self.girder((88,52),(88,62),LAKE[3]);
        // Broad, angular shoulder carving and visible right side of shirt.
        self.exhibit_face(&[(82,33),(95,26),(110,29),(119,36),(115,48),(111,51),(86,51)],BERRY[1],true);
        self.exhibit_face(&[(82,33),(95,29),(111,32),(110,48),(86,48)],BERRY[2],true);
        self.exhibit_face(&[(110,32),(119,36),(115,48),(110,48)],BERRY[0],true);
        if self.snow {self.girder((83,33),(93,30),SNOW);self.girder((107,31),(113,33),ICE);}
        // Cloth check is asymmetric on two planes; use a darker stripe,
        // not a square checkerboard on the entire torso.
        for y in [36,42] {self.girder((86,y),(109,y+1),BERRY[1]);}
        for x in [91,101] {self.girder((x,33),(x-1,47),BERRY[1]);}
        self.girder((88,34),(89,45),BERRY[3]);
        self.exhibit_face(&[(86,48),(111,48),(110,51),(87,51)],BEAM,true);
        self.rect(96,48,5,3,BRASS);self.dot(98,49,LINE);
        self.girder((90,32),(92,46),CEDAR[3]);
        self.girder((105,33),(103,46),CEDAR[3]);
        self.dot(92,45,GOLD);self.dot(103,45,GOLD);
        // Left bent arm reaches toward the lantern; right elbow rests
        // behind the body. Small gloved hands instead of box-sized fists.
        self.exhibit_face(&[(84,33),(89,38),(82,43),(78,44),(75,41),(79,36)],BERRY[2],true);
        self.exhibit_face(&[(76,40),(81,43),(78,47),(72,45),(72,42)],CEDAR[3],true);
        self.exhibit_face(&[(115,35),(119,37),(120,45),(116,50),(112,46)],BERRY[1],true);
        self.exhibit_face(&[(114,46),(118,46),(117,51),(112,52),(111,49)],CEDAR[2],true);
        // Face is a small carved adult proportion, with genuine top and
        // right side planes. Top cap extends backward, not a flat red band.
        self.depth=EAVE;
        self.exhibit_face(&[(89,16),(99,12),(109,16),(111,24),(106,33),(96,35),(89,29),(87,22)],IVORY[2],true);
        self.exhibit_face(&[(99,13),(109,16),(111,24),(106,32),(102,32),(103,24)],CEDAR[2],false);
        self.exhibit_face(&[(90,18),(99,17),(103,22),(101,28),(95,29),(89,25)],IVORY[3],false);
        self.girder((92,21),(94,21),BEAM);self.dot(94,22,LINE);
        self.girder((99,21),(101,22),BEAM);self.dot(100,23,LINE);
        self.girder((97,22),(96,25),CEDAR[2]);self.dot(98,25,IVORY[4]);
        self.exhibit_face(&[(89,25),(95,28),(100,26),(105,25),(107,30),(101,35),(94,33),(89,30)],BEAM,true);
        self.girder((94,30),(99,31),CEDAR[2]);self.dot(97,28,IVORY[2]);
        self.exhibit_face(&[(87,17),(90,11),(98,7),(106,9),(112,14),(111,19),(103,21),(90,19)],BERRY[2],true);
        self.exhibit_face(&[(90,12),(98,8),(106,10),(110,14),(101,16),(91,15)],if self.snow {SNOW}else{BERRY[3]},true);
        self.exhibit_face(&[(85,17),(90,15),(103,17),(112,18),(113,21),(102,22),(87,21)],BERRY[1],true);
        self.girder((90,17),(102,19),if self.snow {ICE}else{BERRY[4]});
    }
}

#[cfg(test)]
mod tests {
    use crate::bevy_shell::building_pixels::{art::draw,plots::{Kind,Plot}};

    #[test]
    fn logging_memorial_exposes_overhead_log_surfaces_and_seasonal_statue_caps() {
        let plot=Plot{x:32,y:60,width:16,height:12,full_height:96,crop:0,
            rear_inset:0,door:-1,double:false,seed:0,snow:false,kind:Kind::LogSled};
        let clear=draw(plot,"day");
        let winter=draw(Plot{snow:true,..plot},"day");
        assert_eq!(clear.len(),128*96);
        assert_eq!(winter.len(),clear.len());
        let count=|pixels:&[[u8;3]],x0:usize,y0:usize,x1:usize,y1:usize,rgb:[u8;3]| {
            (y0..y1).map(|y|pixels[y*128+x0..y*128+x1].iter().filter(|&&p|p==rgb).count()).sum::<usize>()
        };
        // Broad physical upper cap and bark roof read, neither frontal
        // costume faces nor an indiscriminate snow-colored full statue.
        assert!(count(&clear,86,7,113,22,[249,117,86])>60);
        assert!(count(&winter,86,7,113,22,[246,255,251])>60);
        assert!(count(&clear,15,20,68,57,[223,150,81])>130);
        assert!(count(&winter,15,20,68,57,[246,255,251])>200);
        assert!(count(&clear,15,69,80,76,[225,200,170])>250);
        assert!(count(&winter,15,69,80,76,[246,255,251])>250);
        assert!(count(&clear,4,79,48,88,[177,155,156])>280);
        assert_eq!(count(&clear,4,79,48,88,[177,155,156]),
            count(&winter,4,79,48,88,[177,155,156]));
    }
}
