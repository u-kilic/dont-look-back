// TODO: add Game and Ctx integration (coins, sounds, vfx?)
#[allow(dead_code)]
pub fn check_all_collision(level: &mut Level) {
    tile_creature_col(level);
    tile_enemy_projectile_col(level);
    tile_player_projectile_col(level);
    tile_item_col(level);
    creature_player_projectile_col(level);
    player_creature_col(level);
    player_enemy_projectile_col(level);
    let (player_cols, _item_cols) = player_item_col(level);
    player_tile_col(level);
}

// The rest comes when tiles grow a spine and a box around that spine
fn tile_creature_col(level: &mut Level) -> (Vec<CollisionData>, Vec<CollisionData>) {
    let _ = level;
    unimplemented!();
}

fn tile_enemy_projectile_col(level: &mut Level) -> (Vec<CollisionData>, Vec<CollisionData>) {
    let _ = level;
    unimplemented!()
}

fn tile_player_projectile_col(level: &mut Level) -> (Vec<CollisionData>, Vec<CollisionData>) {
    let _ = level;
    unimplemented!()
}

fn tile_item_col(level: &mut Level) -> (Vec<CollisionData>, Vec<CollisionData>) {
    let _ = level;
    unimplemented!()
}

fn creature_player_projectile_col(level: &mut Level) -> (Vec<CollisionData>, Vec<CollisionData>) {
    let creature_player_projectile_col =
    check_collisions(&level.creatures, &level.player_projectiles);
    apply_collision_effects(&mut level.creatures, &creature_player_projectile_col.0);
    apply_collision_effects(
        &mut level.player_projectiles,
        &creature_player_projectile_col.1,
    );
    creature_player_projectile_col
}

fn player_creature_col(level: &mut Level) -> (Vec<CollisionData>, Vec<CollisionData>) {
    let player_ref: &mut [Player] = from_mut(&mut level.player); // me when I get transformed into a slice of myself
    let player_creature_col = check_collisions(player_ref, &level.creatures);
    apply_collision_effects(player_ref, &player_creature_col.0);
    apply_collision_effects(&mut level.creatures, &player_creature_col.1);
    player_creature_col
}

fn player_enemy_projectile_col(level: &mut Level) -> (Vec<CollisionData>, Vec<CollisionData>) {
    let player_ref: &mut [Player] = from_mut(&mut level.player); // me when I get transformed into a slice of myself
    let player_enemy_projectile_col = check_collisions(player_ref, &level.enemy_projectiles);
    apply_collision_effects(player_ref, &player_enemy_projectile_col.0);
    apply_collision_effects(&mut level.creatures, &player_enemy_projectile_col.1);
    player_enemy_projectile_col
}

fn player_item_col(level: &mut Level) -> (Vec<CollisionData>, Vec<CollisionData>) {
    let player_ref: &mut [Player] = from_mut(&mut level.player); // me when I get transformed into a slice of myself
    let player_item_col = check_collisions(player_ref, &level.items);
    apply_collision_effects(player_ref, &player_item_col.0);
    apply_collision_effects(&mut level.creatures, &player_item_col.1);
    player_item_col
}

fn player_tile_col(level: &mut Level) -> (Vec<CollisionData>, Vec<CollisionData>) {
    let _ = level;
    unimplemented!()
}
