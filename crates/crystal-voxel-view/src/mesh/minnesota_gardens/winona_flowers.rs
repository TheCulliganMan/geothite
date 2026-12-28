//! Authentic Winona classic perennial beds. Only the 17 mounted native
//! all-FLOOR $04 plots (four source glyph03 blooms each) go dormant; the
//! separate woody avenue shrubs are real winterberry and retain fruit.
use bevy::prelude::IVec2;
use crystal_render_api::VisualTileSource;

pub(super) const PLOTS:[[i32;2];17]=[
    [4,4],[20,4],[22,4],[20,6],[22,6],[4,8],[20,10],[4,12],
    [10,12],[18,12],[20,12],[4,14],[8,16],[4,20],[10,22],[16,22],[22,22],
];

pub(super) fn dormant(map:&str,pos:IVec2,source:&VisualTileSource)->bool {
    if map!="MnWinona"||source.tileset_id.as_ref()!="johto_glacier_rail"
        ||source.metatile_id!=4||source.tile_index!=3
        ||!matches!((source.subtile_column,source.subtile_row),(1,1)|(3,1)|(0,2)|(2,2))
    {return false;}
    let origin=pos-IVec2::new(i32::from(source.subtile_column),i32::from(source.subtile_row));
    PLOTS.iter().any(|&[x,y]|origin==IVec2::new(x*2,y*2))
}
