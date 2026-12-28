use std::{collections::BTreeMap, env, fs, path::PathBuf};

use anyhow::{Context, Result, ensure};
use crystal_assets::{AssetRoot, read_loaded_verified_compiled_game_pack, timber_interiors};
use crystal_runtime::CrystalRuntime;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// Static whole-region review. No player, renderer, save or game input.
/// This is the normal verified runtime loader, not raw archive inspection.
fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).map(PathBuf::from).collect();
    let [pack,output] = args.as_slice() else {
        anyhow::bail!("usage: audit_interior_tile_banks VERIFIED_PACK NEW_JSON");
    };
    ensure!(!output.exists(),"choose a fresh output JSON");
    let root=AssetRoot::new(pack.parent().context("pack directory")?);
    let loaded=read_loaded_verified_compiled_game_pack(pack)?;
    let runtime=CrystalRuntime::from_loaded_compiled_pack(&root,loaded)?;
    let data=runtime.data();
    let mut banks=BTreeMap::<String,Value>::new();
    let mut maps=BTreeMap::<String,Value>::new();
    let mut glyphs=BTreeMap::<String,Value>::new();
    for (name,m) in &data.maps {
        if !name.starts_with("Mn") && !crystal_assets::link_club::is_link_club_map(name)
            && !matches!(name.as_str(),"MobileBattleRoom"|"MobileTradeRoom") { continue; }
        let env=m.attributes.environment.as_deref().unwrap_or("");
        if !matches!(env,"INDOOR"|"GATE"|"DUNGEON"|"CAVE"|"ENVIRONMENT_5") { continue; }
        let bank=&m.attributes.tileset_name;
        let width=usize::from(m.attributes.width);
        let height=usize::from(m.attributes.height);
        ensure!(m.blocks.len()==width*height,"effective geometry {name}");
        let def=data.tilesets.get(bank).context("effective tileset")?;
        let layout=runtime.runtime_file(&format!("data/tilesets/{bank}_metatiles.bin")).unwrap_or(&[]);
        if !banks.contains_key(bank) {
            let mut files=BTreeMap::<String,String>::new();
            for path in [format!("data/tilesets/{bank}_metatiles.bin"),format!("data/tilesets/{bank}_repaint.json"),
                format!("data/tilesets/{bank}_foregrounds.json"),format!("gfx/tilesets/{bank}.2bpp"),
                format!("gfx/tilesets/{bank}.png"),format!("gfx/tilesets/{bank}.pal")] {
                if let Some(bytes)=runtime.runtime_file(&path) {
                    files.insert(path,format!("{:x}",Sha256::digest(bytes)));
                }
            }
            banks.insert(bank.clone(),json!({"layout":layout,"collision":def.collision,"palette_map":def.palette_map,"source_files":files}));
        }
        // Exact eligibility in timber_rooms.rs; native gym shape owners run
        // before timber projection and are explicitly not mislabeled fallback.
        let eligible=matches!(env,"INDOOR"|"GATE") || name=="MnLeagueLobby"
            || (env=="DUNGEON" && (timber_interiors::headquarters(name)
                || timber_interiors::has_landmark_plan(name)
                || matches!(name.as_str(),"MnMinneapolisFoundryMuseum"|"MnMinneapolisBattleClub")));
        let gym_special=matches!(name.as_str(),"MnMankatoGym"|"MnMinneapolisGym");
        let mut room = if eligible && !gym_special {
            timber_interiors::resolve(name,bank,width,&m.blocks,layout)?
        } else { None };
        // Same collision-equivalence guard as the field renderer.
        let mut rejected=false;
        if let Some(projection)=&room {
            if projection.cells.len()!=m.blocks.len()*4 {
                rejected=true;
            } else {
                for (i,cell) in projection.cells.iter().enumerate() {
                    let Some(cell)=cell else {continue};
                    let block=m.blocks[i/(width*4)*width+i%(width*2)/2];
                    if block!=cell.block {
                        let a=def.collision.get(&format!("{block:02x}"));
                        let b=def.collision.get(&format!("{:02x}",cell.block));
                        if a.is_none()||a!=b {rejected=true;break}
                    }
                }
            }
        }
        if rejected { room=None; }
        let mut painted=0;
        let mut cells=Vec::with_capacity(m.blocks.len()*4);
        for y in 0..height*2 {
            for x in 0..width*2 {
                let block=m.blocks[y/2*width+x/2];
                let role=def.collision.get(&format!("{block:02x}")).and_then(|c|c.get(y%2*2+x%2));
                let start=usize::from(block)*16+y%2*8+x%2*2;
                let slots:Vec<_>=[0,1,4,5].iter().map(|o|layout.get(start+o).copied()).collect();
                let projection=room.as_ref().and_then(|r|r.cells.get(y*width*2+x)).and_then(|c|*c);
                let owner=if let Some(cell)=projection {
                    painted+=1;
                    let class=cell.classic();
                    let keys:Vec<_>=class.glyphs().iter().map(|g| {
                        let mut bytes=g.indices.to_vec();
                        bytes.extend(g.colors);
                        let key=format!("{:x}",Sha256::digest(&bytes));
                        glyphs.entry(key.clone()).or_insert_with(||json!({"indices":g.indices.to_vec(),"colors":g.colors,
                            "uniform":g.indices.iter().all(|&i|i==g.indices[0]),"zero_mask_pixels":g.indices.iter().filter(|&&i|i==0).count()}));
                        key
                    }).collect();
                    json!({"kind":"timber_projected","source_name":class.name,
                        "original_cell":cell.name,"glyphs":keys,"overhang":class.overhang().is_some()})
                } else if gym_special {
                    json!({"kind":"special_gym_renderer_not_covered"})
                } else if rejected {
                    json!({"kind":"timber_collision_rejected"})
                } else {
                    json!({"kind":"native_pack_or_other_renderer"})
                };
                cells.push(json!({"x":x,"y":y,"metatile":block,"quadrant":y%2*2+x%2,"role":role,
                    "native_tile_ids":slots,"owner":owner}));
            }
        }
        maps.insert(name.clone(),json!({"bank":bank,"environment":env,"width":width,"height":height,
            "timber_eligible":eligible,"timber_projection_rejected":rejected,"painted_cells":painted,
            "cells":cells,"sheet":room.as_ref().and_then(|r|r.sheet.as_ref())}));
    }
    fs::write(output,serde_json::to_vec(&json!({"pack_content":runtime.pack_identity().content_hash,
        "maps":maps,"banks":banks,"projected_glyphs":glyphs,
        "limitations":"Timber ownership is source-resolved (collision guard); dynamic tile and special game renderer overlays are not asserted as raw or unapproved."
    }))?)?;
    println!("Audited {} installed indoor/cave maps, {} raw banks, {} distinct projected glyphs",maps.len(),banks.len(),glyphs.len());
    Ok(())
}
