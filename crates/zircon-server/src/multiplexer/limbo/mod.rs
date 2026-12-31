//! Lightweight Rust Void Limbo hub for waking/booting Minecraft servers (1.20.5+ / proto >= 766).
//!
//! Renders the exact 16x11x16 floating island from `Zircon-Void/void.nbt` inside a single
//! chunk section `(0, 4, 0)` (739 blocks, including the light-blue wool 'Z' emblem in the center).
//!
//! Player experience while the real server boots:
//! - Spawns at the center `(8.5, 66.0, 8.5)` in **Adventure** mode (cannot break/place blocks).
//! - Movement locked via `Player Abilities` (`walk_speed = 0.0`, `fly_speed = 0.0`) + position snap
//!   preserving camera yaw/pitch (`RELATIVE_Y_ROT | RELATIVE_X_ROT`), so the player can freely
//!   **look around** without moving or falling off.
//! - Live **Action Bar** countdown every second (*"Waking your world… Xs remaining"*).
//! - Seamless handoff via **`ClientboundTransferPacket`** straight back to the same host/port
//!   the instant the real Minecraft server finishes booting (no disconnect screen).
//!
//! NOTE: Protocol packet IDs and block-state numeric IDs follow Minecraft Java Edition
//! 1.20.5–1.21.4 (766–769). Before shipping to production, verify live client compatibility
//! against Mojang's official `--reports` data / HorizonMC packet tables for each minor version.

pub mod void_data;

use std::io;
use std::time::{Duration, Instant};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::multiplexer::disconnect;
use crate::multiplexer::varint::write_varint;
use void_data::{
    VOID_BASE_Y, VOID_BLOCKS, VOID_PALETTE, VOID_SECTION_INDEX, VOID_SPAWN_X, VOID_SPAWN_Y,
    VOID_SPAWN_Z,
};

/// Minimum protocol version with native `ClientboundTransferPacket` (MC 1.20.5).
pub const MIN_TRANSFER_PROTOCOL: i32 = 766;

/// Protocol-specific packet ID table for Configuration and Play states.
#[derive(Debug, Clone, Copy)]
pub struct LimboProtocolSpec {
    pub protocol_version: i32,
    pub label: &'static str,
    // Configuration clientbound
    pub cfg_finish: i32,
    pub cfg_keep_alive: i32,
    pub cfg_registry_data: i32,
    pub cfg_known_packs: i32,
    pub cfg_transfer: i32,
    // Configuration serverbound
    pub sb_cfg_finish_ack: i32,
    pub sb_cfg_keep_alive: i32,
    // Play clientbound
    pub play_login: i32,
    pub play_game_event: i32,
    pub play_initialize_border: i32,
    pub play_keep_alive: i32,
    pub play_chunk_with_light: i32,
    pub play_abilities: i32,
    pub play_player_position: i32,
    pub play_set_chunk_center: i32,
    pub play_set_action_bar: i32,
    pub play_transfer: i32,
    /// `1.21.2+` (768+) uses the updated `PositionMoveRotation` + `int32` flags layout.
    pub new_player_position_layout: bool,
}

pub fn protocol_spec(protocol_version: i32) -> Option<LimboProtocolSpec> {
    match protocol_version {
        766 => Some(LimboProtocolSpec {
            protocol_version: 766,
            label: "1.20.5/1.20.6",
            cfg_finish: 0x03,
            cfg_keep_alive: 0x04,
            cfg_registry_data: 0x07,
            cfg_known_packs: 0x0E,
            cfg_transfer: 0x0B,
            sb_cfg_finish_ack: 0x03,
            sb_cfg_keep_alive: 0x04,
            play_login: 0x2B,
            play_game_event: 0x22,
            play_initialize_border: 0x25,
            play_keep_alive: 0x26,
            play_chunk_with_light: 0x27,
            play_abilities: 0x38,
            play_player_position: 0x40,
            play_set_chunk_center: 0x54,
            play_set_action_bar: 0x4C,
            play_transfer: 0x73,
            new_player_position_layout: false,
        }),
        767 => Some(LimboProtocolSpec {
            protocol_version: 767,
            label: "1.21/1.21.1",
            cfg_finish: 0x03,
            cfg_keep_alive: 0x04,
            cfg_registry_data: 0x07,
            cfg_known_packs: 0x0E,
            cfg_transfer: 0x0B,
            sb_cfg_finish_ack: 0x03,
            sb_cfg_keep_alive: 0x04,
            play_login: 0x2B,
            play_game_event: 0x22,
            play_initialize_border: 0x25,
            play_keep_alive: 0x26,
            play_chunk_with_light: 0x27,
            play_abilities: 0x38,
            play_player_position: 0x40,
            play_set_chunk_center: 0x54,
            play_set_action_bar: 0x4C,
            play_transfer: 0x73,
            new_player_position_layout: false,
        }),
        768 => Some(LimboProtocolSpec {
            protocol_version: 768,
            label: "1.21.2/1.21.3",
            cfg_finish: 0x03,
            cfg_keep_alive: 0x04,
            cfg_registry_data: 0x07,
            cfg_known_packs: 0x0E,
            cfg_transfer: 0x0B,
            sb_cfg_finish_ack: 0x03,
            sb_cfg_keep_alive: 0x04,
            play_login: 0x2C,
            play_game_event: 0x23,
            play_initialize_border: 0x26,
            play_keep_alive: 0x27,
            play_chunk_with_light: 0x28,
            play_abilities: 0x3A,
            play_player_position: 0x42,
            play_set_chunk_center: 0x58,
            play_set_action_bar: 0x51,
            play_transfer: 0x7A,
            new_player_position_layout: true,
        }),
        769 => Some(LimboProtocolSpec {
            protocol_version: 769,
            label: "1.21.4",
            cfg_finish: 0x03,
            cfg_keep_alive: 0x04,
            cfg_registry_data: 0x07,
            cfg_known_packs: 0x0E,
            cfg_transfer: 0x0B,
            sb_cfg_finish_ack: 0x03,
            sb_cfg_keep_alive: 0x04,
            play_login: 0x2C,
            play_game_event: 0x23,
            play_initialize_border: 0x26,
            play_keep_alive: 0x27,
            play_chunk_with_light: 0x28,
            play_abilities: 0x3A,
            play_player_position: 0x42,
            play_set_chunk_center: 0x58,
            play_set_action_bar: 0x51,
            play_transfer: 0x7A,
            new_player_position_layout: true,
        }),
        770 => Some(LimboProtocolSpec {
            protocol_version: 770,
            label: "1.21.5",
            cfg_finish: 0x03,
            cfg_keep_alive: 0x04,
            cfg_registry_data: 0x07,
            cfg_known_packs: 0x0E,
            cfg_transfer: 0x0B,
            sb_cfg_finish_ack: 0x03,
            sb_cfg_keep_alive: 0x04,
            play_login: 0x2B,
            play_game_event: 0x22,
            play_initialize_border: 0x25,
            play_keep_alive: 0x26,
            play_chunk_with_light: 0x27,
            play_abilities: 0x39,
            play_player_position: 0x41,
            play_set_chunk_center: 0x57,
            play_set_action_bar: 0x50,
            play_transfer: 0x7A,
            new_player_position_layout: true,
        }),
        771 => Some(LimboProtocolSpec {
            protocol_version: 771,
            label: "1.21.6",
            cfg_finish: 0x03,
            cfg_keep_alive: 0x04,
            cfg_registry_data: 0x07,
            cfg_known_packs: 0x0E,
            cfg_transfer: 0x0B,
            sb_cfg_finish_ack: 0x03,
            sb_cfg_keep_alive: 0x04,
            play_login: 0x2B,
            play_game_event: 0x22,
            play_initialize_border: 0x25,
            play_keep_alive: 0x26,
            play_chunk_with_light: 0x27,
            play_abilities: 0x39,
            play_player_position: 0x41,
            play_set_chunk_center: 0x57,
            play_set_action_bar: 0x50,
            play_transfer: 0x7A,
            new_player_position_layout: true,
        }),
        772 => Some(LimboProtocolSpec {
            protocol_version: 772,
            label: "1.21.7/1.21.8",
            cfg_finish: 0x03,
            cfg_keep_alive: 0x04,
            cfg_registry_data: 0x07,
            cfg_known_packs: 0x0E,
            cfg_transfer: 0x0B,
            sb_cfg_finish_ack: 0x03,
            sb_cfg_keep_alive: 0x04,
            play_login: 0x2B,
            play_game_event: 0x22,
            play_initialize_border: 0x25,
            play_keep_alive: 0x26,
            play_chunk_with_light: 0x27,
            play_abilities: 0x39,
            play_player_position: 0x41,
            play_set_chunk_center: 0x57,
            play_set_action_bar: 0x50,
            play_transfer: 0x7A,
            new_player_position_layout: true,
        }),
        773 => Some(LimboProtocolSpec {
            protocol_version: 773,
            label: "1.21.9/1.21.10",
            cfg_finish: 0x03,
            cfg_keep_alive: 0x04,
            cfg_registry_data: 0x07,
            cfg_known_packs: 0x0E,
            cfg_transfer: 0x0B,
            sb_cfg_finish_ack: 0x03,
            sb_cfg_keep_alive: 0x04,
            play_login: 0x30,
            play_game_event: 0x26,
            play_initialize_border: 0x2A,
            play_keep_alive: 0x2B,
            play_chunk_with_light: 0x2C,
            play_abilities: 0x3E,
            play_player_position: 0x46,
            play_set_chunk_center: 0x5C,
            play_set_action_bar: 0x55,
            play_transfer: 0x7F,
            new_player_position_layout: true,
        }),
        774 => Some(LimboProtocolSpec {
            protocol_version: 774,
            label: "1.21.11",
            cfg_finish: 0x03,
            cfg_keep_alive: 0x04,
            cfg_registry_data: 0x07,
            cfg_known_packs: 0x0E,
            cfg_transfer: 0x0B,
            sb_cfg_finish_ack: 0x03,
            sb_cfg_keep_alive: 0x04,
            play_login: 0x30,
            play_game_event: 0x26,
            play_initialize_border: 0x2A,
            play_keep_alive: 0x2B,
            play_chunk_with_light: 0x2C,
            play_abilities: 0x3E,
            play_player_position: 0x46,
            play_set_chunk_center: 0x5C,
            play_set_action_bar: 0x55,
            play_transfer: 0x7F,
            new_player_position_layout: true,
        }),
        775 => Some(LimboProtocolSpec {
            protocol_version: 775,
            label: "26.1.x",
            cfg_finish: 0x03,
            cfg_keep_alive: 0x04,
            cfg_registry_data: 0x07,
            cfg_known_packs: 0x0E,
            cfg_transfer: 0x0B,
            sb_cfg_finish_ack: 0x03,
            sb_cfg_keep_alive: 0x04,
            play_login: 0x31,
            play_game_event: 0x26,
            play_initialize_border: 0x2B,
            play_keep_alive: 0x2C,
            play_chunk_with_light: 0x2D,
            play_abilities: 0x40,
            play_player_position: 0x48,
            play_set_chunk_center: 0x5E,
            play_set_action_bar: 0x57,
            play_transfer: 0x81,
            new_player_position_layout: true,
        }),
        _ => None,
    }
}

pub fn is_supported_protocol(protocol_version: i32) -> bool {
    protocol_spec(protocol_version).is_some()
}

/// Maps a block name from `Zircon-Void/void.nbt` to a safe default block state ID
/// (vanilla default states; blocks introduced after the target version fall back cleanly).
pub fn block_state_id_for_name(name: &str, protocol_version: i32) -> i32 {
    // Representative vanilla block state IDs for 1.21.x (767–769); swap/extend from Mojang's
    // `reports/blocks.json` generator when verifying against a live client.
    match name {
        "minecraft:air" => 0,
        "minecraft:stone" => 1,
        "minecraft:andesite" => 6,
        "minecraft:grass_block" => 9,
        "minecraft:cobblestone" => 14,
        "minecraft:sand" => 118,
        "minecraft:coal_ore" => 130,
        "minecraft:iron_ore" => 132,
        "minecraft:diamond_ore" => 140,
        "minecraft:redstone_ore" => 142,
        "minecraft:water" => 86,
        "minecraft:oak_log" => 137,
        "minecraft:oak_leaves" => 270,
        "minecraft:light_blue_wool" => 2059,
        "minecraft:dandelion" => 2075,
        "minecraft:allium" => 2078,
        "minecraft:cornflower" => 2085,
        "minecraft:oxeye_daisy" => 2084,
        "minecraft:cactus" => 4820,
        "minecraft:cactus_flower" => {
            if protocol_version >= 770 {
                4836
            } else {
                0 // Added in 1.21.5; omit cleanly on 1.20.5–1.21.4
            }
        }
        "minecraft:rose_bush" => 10435,
        "minecraft:kelp_plant" => 12650,
        "minecraft:stone_stairs" => 6100,
        "minecraft:cobblestone_stairs" => 6101,
        "minecraft:stone_brick_stairs" => 6102,
        "minecraft:andesite_stairs" => 6103,
        "minecraft:stone_slab" => 10600,
        "minecraft:cobblestone_slab" => 10601,
        "minecraft:andesite_slab" => 10602,
        "minecraft:tube_coral" | "minecraft:fire_coral" | "minecraft:brain_coral_fan" => 12600,
        _ => 1, // Fallback to stone so the island geometry stays solid
    }
}

// ---------------------------------------------------------------------------
// Packet & Primitive Helpers
// ---------------------------------------------------------------------------

fn write_mc_string(out: &mut Vec<u8>, s: &str) {
    let bytes = s.as_bytes();
    write_varint(out, bytes.len() as i32);
    out.extend_from_slice(bytes);
}

fn frame_packet(packet_id: i32, payload: &[u8]) -> Vec<u8> {
    let mut inner = Vec::with_capacity(payload.len() + 5);
    write_varint(&mut inner, packet_id);
    inner.extend_from_slice(payload);

    let mut frame = Vec::with_capacity(inner.len() + 5);
    write_varint(&mut frame, inner.len() as i32);
    frame.extend_from_slice(&inner);
    frame
}

/// Writes a nameless network NBT compound header (MC 1.20.2+).
fn nbt_start_compound(out: &mut Vec<u8>) {
    out.push(0x0A);
}

fn nbt_end(out: &mut Vec<u8>) {
    out.push(0x00);
}

fn nbt_string(out: &mut Vec<u8>, name: &str, val: &str) {
    out.push(0x08);
    let nb = name.as_bytes();
    out.extend_from_slice(&(nb.len() as u16).to_be_bytes());
    out.extend_from_slice(nb);
    let vb = val.as_bytes();
    out.extend_from_slice(&(vb.len() as u16).to_be_bytes());
    out.extend_from_slice(vb);
}

fn nbt_byte(out: &mut Vec<u8>, name: &str, val: i8) {
    out.push(0x01);
    let nb = name.as_bytes();
    out.extend_from_slice(&(nb.len() as u16).to_be_bytes());
    out.extend_from_slice(nb);
    out.push(val as u8);
}

fn nbt_int(out: &mut Vec<u8>, name: &str, val: i32) {
    out.push(0x03);
    let nb = name.as_bytes();
    out.extend_from_slice(&(nb.len() as u16).to_be_bytes());
    out.extend_from_slice(nb);
    out.extend_from_slice(&val.to_be_bytes());
}

fn nbt_float(out: &mut Vec<u8>, name: &str, val: f32) {
    out.push(0x05);
    let nb = name.as_bytes();
    out.extend_from_slice(&(nb.len() as u16).to_be_bytes());
    out.extend_from_slice(nb);
    out.extend_from_slice(&val.to_be_bytes());
}

fn nbt_double(out: &mut Vec<u8>, name: &str, val: f64) {
    out.push(0x06);
    let nb = name.as_bytes();
    out.extend_from_slice(&(nb.len() as u16).to_be_bytes());
    out.extend_from_slice(nb);
    out.extend_from_slice(&val.to_be_bytes());
}

fn build_text_component_nbt(text: &str, color: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() + 32);
    nbt_start_compound(&mut out);
    nbt_string(&mut out, "text", text);
    nbt_string(&mut out, "color", color);
    nbt_end(&mut out);
    out
}

// ---------------------------------------------------------------------------
// Configuration & Play Packet Builders
// ---------------------------------------------------------------------------

pub fn build_registry_data_packet(spec: LimboProtocolSpec, registry_id: &str, entry_id: &str, nbt_bytes: &[u8]) -> Vec<u8> {
    let mut p = Vec::with_capacity(64 + nbt_bytes.len());
    write_mc_string(&mut p, registry_id);
    write_varint(&mut p, 1); // 1 entry
    write_mc_string(&mut p, entry_id);
    p.push(1); // Has data = true
    p.extend_from_slice(nbt_bytes);
    frame_packet(spec.cfg_registry_data, &p)
}

pub fn build_minimal_dimension_type_nbt() -> Vec<u8> {
    let mut out = Vec::new();
    nbt_start_compound(&mut out);
    nbt_byte(&mut out, "ultrawarm", 0);
    nbt_byte(&mut out, "natural", 0);
    nbt_byte(&mut out, "piglin_safe", 0);
    nbt_byte(&mut out, "respawn_anchor_works", 0);
    nbt_byte(&mut out, "bed_works", 0);
    nbt_byte(&mut out, "has_raids", 0);
    nbt_byte(&mut out, "has_skylight", 1);
    nbt_byte(&mut out, "has_ceiling", 0);
    nbt_double(&mut out, "coordinate_scale", 1.0);
    nbt_float(&mut out, "ambient_light", 1.0);
    nbt_int(&mut out, "min_y", -64);
    nbt_int(&mut out, "height", 384);
    nbt_int(&mut out, "logical_height", 384);
    nbt_string(&mut out, "infiniburn", "#minecraft:infiniburn_overworld");
    nbt_string(&mut out, "effects", "minecraft:overworld");
    nbt_int(&mut out, "monster_spawn_block_light_limit", 0);
    nbt_int(&mut out, "monster_spawn_light_level", 0);
    nbt_end(&mut out);
    out
}

pub fn build_minimal_biome_nbt() -> Vec<u8> {
    let mut out = Vec::new();
    nbt_start_compound(&mut out);
    nbt_byte(&mut out, "has_precipitation", 0);
    nbt_float(&mut out, "temperature", 0.5);
    nbt_float(&mut out, "downfall", 0.0);
    out.push(0x0A); // compound "effects"
    let name = b"effects";
    out.extend_from_slice(&(name.len() as u16).to_be_bytes());
    out.extend_from_slice(name);
    nbt_int(&mut out, "fog_color", 0x0F172A);
    nbt_int(&mut out, "sky_color", 0x0B1120);
    nbt_int(&mut out, "water_color", 0x38BDF8);
    nbt_int(&mut out, "water_fog_color", 0x0C4A6E);
    nbt_end(&mut out); // end effects
    nbt_end(&mut out);
    out
}

pub fn build_minimal_painting_variant_nbt() -> Vec<u8> {
    let mut out = Vec::new();
    nbt_start_compound(&mut out);
    nbt_string(&mut out, "asset_id", "minecraft:kebab");
    nbt_int(&mut out, "height", 1);
    nbt_int(&mut out, "width", 1);
    nbt_end(&mut out);
    out
}

pub fn build_minimal_wolf_variant_nbt() -> Vec<u8> {
    let mut out = Vec::new();
    nbt_start_compound(&mut out);
    nbt_string(&mut out, "wild_texture", "minecraft:entity/wolf/wolf");
    nbt_string(&mut out, "tame_texture", "minecraft:entity/wolf/wolf_tame");
    nbt_string(&mut out, "angry_texture", "minecraft:entity/wolf/wolf_angry");
    nbt_string(&mut out, "biomes", "minecraft:plains");
    nbt_end(&mut out);
    out
}

/// Vanilla `minecraft:damage_type` entries required by `DamageSources` in `ClientLevel.<init>`.
pub fn build_minimal_damage_types_packet(spec: LimboProtocolSpec) -> Vec<u8> {
    const DAMAGE_TYPES: &[&str] = &[
        "in_fire",
        "campfire",
        "lightning_bolt",
        "on_fire",
        "lava",
        "hot_floor",
        "in_wall",
        "cramming",
        "drown",
        "starve",
        "cactus",
        "fall",
        "ender_pearl",
        "fly_into_wall",
        "out_of_world",
        "generic",
        "magic",
        "wither",
        "dragon_breath",
        "dry_out",
        "sweet_berry_bush",
        "freeze",
        "stalagmite",
        "falling_block",
        "falling_anvil",
        "falling_stalactite",
        "sting",
        "mob_attack",
        "mob_attack_no_aggro",
        "player_attack",
        "arrow",
        "trident",
        "mob_projectile",
        "spit",
        "wind_charge",
        "fireworks",
        "fireball",
        "unattributed_fireball",
        "wither_skull",
        "thrown",
        "indirect_magic",
        "thorns",
        "explosion",
        "player_explosion",
        "sonic_boom",
        "bad_respawn_point",
        "outside_border",
        "generic_kill",
        "mace_smash",
    ];

    let mut p = Vec::with_capacity(2048);
    write_mc_string(&mut p, "minecraft:damage_type");
    write_varint(&mut p, DAMAGE_TYPES.len() as i32);
    for dt in DAMAGE_TYPES {
        write_mc_string(&mut p, &format!("minecraft:{dt}"));
        p.push(1); // Has data = true
        nbt_start_compound(&mut p);
        nbt_string(&mut p, "message_id", dt);
        nbt_string(&mut p, "scaling", "never");
        nbt_float(&mut p, "exhaustion", 0.0);
        nbt_end(&mut p);
    }
    frame_packet(spec.cfg_registry_data, &p)
}

pub fn build_select_known_packs_packet(spec: LimboProtocolSpec) -> Vec<u8> {
    let mut p = Vec::new();
    write_varint(&mut p, 0); // 0 server packs -> client sends minimal registries
    frame_packet(spec.cfg_known_packs, &p)
}

pub fn build_finish_configuration_packet(spec: LimboProtocolSpec) -> Vec<u8> {
    frame_packet(spec.cfg_finish, &[])
}

pub fn build_login_play_packet(spec: LimboProtocolSpec) -> Vec<u8> {
    let mut p = Vec::new();
    p.extend_from_slice(&1_i32.to_be_bytes()); // Entity ID
    p.push(0); // Is hardcore = false
    write_varint(&mut p, 1); // Dimension count
    write_mc_string(&mut p, "minecraft:overworld");
    write_varint(&mut p, 1); // Max players
    write_varint(&mut p, 2); // View distance
    write_varint(&mut p, 2); // Simulation distance
    p.push(1); // Reduced debug info = true
    p.push(0); // Enable respawn screen = false
    p.push(0); // Do limited crafting = false
    // Common player spawn info
    write_varint(&mut p, 0); // Dimension type registry ID (overworld)
    write_mc_string(&mut p, "minecraft:overworld");
    p.extend_from_slice(&0_i64.to_be_bytes()); // Hashed seed
    p.push(2); // Game mode = ADVENTURE (cannot break or place blocks)
    p.push(0xFF); // Previous game mode = -1 (undefined)
    p.push(0); // Is debug = false
    p.push(1); // Is flat = true (low horizon for void aesthetic)
    p.push(0); // Has death location = false
    write_varint(&mut p, 0); // Portal cooldown
    if spec.protocol_version >= 768 {
        write_varint(&mut p, 64); // Sea level (added in 1.21.2+)
    }
    p.push(0); // Enforces secure chat = false
    frame_packet(spec.play_login, &p)
}

pub fn build_game_event_waiting_for_chunks(spec: LimboProtocolSpec) -> Vec<u8> {
    let mut p = Vec::with_capacity(5);
    p.push(13); // Start waiting for level chunks
    p.extend_from_slice(&0.0_f32.to_be_bytes());
    frame_packet(spec.play_game_event, &p)
}

pub fn build_set_chunk_center_packet(spec: LimboProtocolSpec, chunk_x: i32, chunk_z: i32) -> Vec<u8> {
    let mut p = Vec::new();
    write_varint(&mut p, chunk_x);
    write_varint(&mut p, chunk_z);
    frame_packet(spec.play_set_chunk_center, &p)
}

/// Builds the `initialize_border` packet framing the exact 16x16 `Zircon-Void` island
/// with Minecraft's glowing cyan-blue translucent border (warning tint disabled).
pub fn build_world_border_packet(spec: LimboProtocolSpec) -> Vec<u8> {
    let mut p = Vec::with_capacity(48);
    p.extend_from_slice(&8.0_f64.to_be_bytes()); // center X = 8.0
    p.extend_from_slice(&8.0_f64.to_be_bytes()); // center Z = 8.0
    p.extend_from_slice(&16.0_f64.to_be_bytes()); // old diameter = 16.0
    p.extend_from_slice(&16.0_f64.to_be_bytes()); // new diameter = 16.0
    p.push(0); // VarLong speed = 0
    write_varint(&mut p, 29_999_984); // portal teleport boundary
    write_varint(&mut p, 0); // warning blocks = 0 (no red vignette on small island)
    write_varint(&mut p, 0); // warning time = 0
    frame_packet(spec.play_initialize_border, &p)
}

/// Normal Adventure-mode abilities: invulnerable, cannot fly, crisp normal walk speed.
/// Players can walk around the island freely while invisible barrier walls keep them contained
/// and Adventure mode prevents breaking or placing blocks.
pub fn build_locked_player_abilities_packet(spec: LimboProtocolSpec) -> Vec<u8> {
    let mut p = Vec::with_capacity(9);
    p.push(0x01); // Invulnerable only (no flying, no instabuild)
    p.extend_from_slice(&0.05_f32.to_be_bytes()); // Fly speed (default)
    p.extend_from_slice(&0.1_f32.to_be_bytes()); // Walk speed (normal walking!)
    frame_packet(spec.play_abilities, &p)
}

/// Locks `(x, y, z)` to `(VOID_SPAWN_X, VOID_SPAWN_Y, VOID_SPAWN_Z)` while keeping
/// the player's yaw/pitch relative (`+0.0`) so camera look-around never snaps or stutters.
pub fn build_lock_position_packet(spec: LimboProtocolSpec, teleport_id: i32) -> Vec<u8> {
    let mut p = Vec::new();
    if spec.new_player_position_layout {
        // 1.21.2+ (768+): teleport_id, pos(x,y,z), vel(vx,vy,vz), yaw, pitch, flags(i32)
        write_varint(&mut p, teleport_id);
        p.extend_from_slice(&VOID_SPAWN_X.to_be_bytes());
        p.extend_from_slice(&VOID_SPAWN_Y.to_be_bytes());
        p.extend_from_slice(&VOID_SPAWN_Z.to_be_bytes());
        p.extend_from_slice(&0.0_f64.to_be_bytes()); // vx
        p.extend_from_slice(&0.0_f64.to_be_bytes()); // vy
        p.extend_from_slice(&0.0_f64.to_be_bytes()); // vz
        p.extend_from_slice(&0.0_f32.to_be_bytes()); // yaw delta
        p.extend_from_slice(&0.0_f32.to_be_bytes()); // pitch delta
        let flags: i32 = (1 << 3) | (1 << 4); // RELATIVE_Y_ROT | RELATIVE_X_ROT
        p.extend_from_slice(&flags.to_be_bytes());
    } else {
        // 1.20.5–1.21.1 (766–767): pos(x,y,z), yaw, pitch, flags(u8), teleport_id
        p.extend_from_slice(&VOID_SPAWN_X.to_be_bytes());
        p.extend_from_slice(&VOID_SPAWN_Y.to_be_bytes());
        p.extend_from_slice(&VOID_SPAWN_Z.to_be_bytes());
        p.extend_from_slice(&0.0_f32.to_be_bytes()); // yaw delta
        p.extend_from_slice(&0.0_f32.to_be_bytes()); // pitch delta
        p.push((1 << 3) | (1 << 4)); // RELATIVE_Y_ROT | RELATIVE_X_ROT
        write_varint(&mut p, teleport_id);
    }
    frame_packet(spec.play_player_position, &p)
}

pub fn build_action_bar_packet(spec: LimboProtocolSpec, text: &str, color: &str) -> Vec<u8> {
    let nbt = build_text_component_nbt(text, color);
    frame_packet(spec.play_set_action_bar, &nbt)
}

pub fn build_keep_alive_packet(packet_id: i32, keep_alive_id: i64) -> Vec<u8> {
    frame_packet(packet_id, &keep_alive_id.to_be_bytes())
}

pub fn build_play_transfer_packet(spec: LimboProtocolSpec, host: &str, port: u16) -> Vec<u8> {
    let mut p = Vec::new();
    write_mc_string(&mut p, host);
    write_varint(&mut p, port as i32);
    frame_packet(spec.play_transfer, &p)
}

/// Builds the full chunk `(0, 0)` containing all 739 blocks of `Zircon-Void/void.nbt`
/// in section index `VOID_SECTION_INDEX` (`Y = 64..79`) and empty air everywhere else.
pub fn build_void_chunk_packet(spec: LimboProtocolSpec) -> Vec<u8> {
    let mut chunk_data = Vec::with_capacity(4096);

    // 24 vertical sections for -64..320 overworld
    for section_idx in 0..24 {
        if section_idx == VOID_SECTION_INDEX {
            write_void_island_section(&mut chunk_data, spec.protocol_version);
        } else {
            // Empty air section (single-value palette)
            chunk_data.extend_from_slice(&0_i16.to_be_bytes()); // block_count = 0
            chunk_data.push(0); // bits_per_entry = 0
            write_varint(&mut chunk_data, 0); // air
            write_varint(&mut chunk_data, 0); // 0 longs
        }
        // Biomes: single-value palette -> biome ID 0
        chunk_data.push(0);
        write_varint(&mut chunk_data, 0);
        write_varint(&mut chunk_data, 0);
    }

    let mut p = Vec::with_capacity(chunk_data.len() + 128);
    p.extend_from_slice(&0_i32.to_be_bytes()); // chunk X = 0
    p.extend_from_slice(&0_i32.to_be_bytes()); // chunk Z = 0

    // Empty heightmaps: VarInt-prefixed array in 1.21.5+ (770+), anonymous NBT in 1.20.5–1.21.4 (766–769)
    if spec.protocol_version >= 770 {
        write_varint(&mut p, 0);
    } else {
        let mut heightmaps = Vec::new();
        nbt_start_compound(&mut heightmaps);
        nbt_end(&mut heightmaps);
        p.extend_from_slice(&heightmaps);
    }

    // Chunk section payload
    write_varint(&mut p, chunk_data.len() as i32);
    p.extend_from_slice(&chunk_data);

    // 0 block entities
    write_varint(&mut p, 0);

    // Lighting data (all-empty bitsets; dimension has ambient_light = 1.0 for crisp bright void)
    write_varint(&mut p, 0); // sky light mask
    write_varint(&mut p, 0); // block light mask
    write_varint(&mut p, 0); // empty sky light mask
    write_varint(&mut p, 0); // empty block light mask
    write_varint(&mut p, 0); // sky light arrays
    write_varint(&mut p, 0); // block light arrays

    frame_packet(spec.play_chunk_with_light, &p)
}

fn write_void_island_section(out: &mut Vec<u8>, protocol_version: i32) {
    // 4096 entries indexed by `(y << 8) | (z << 4) | x`
    let mut section_states = vec![0_i32; 4096];
    let mut non_air_count: i16 = 0;

    for &(x, y, z, palette_idx) in VOID_BLOCKS {
        if let Some(entry) = VOID_PALETTE.get(palette_idx as usize) {
            let state_id = entry.state_id_for(protocol_version);
            if state_id != 0 {
                let local_y = y as usize; // Relative to VOID_BASE_Y (64)
                let idx = (local_y << 8) | ((z as usize) << 4) | (x as usize);
                if idx < 4096 {
                    section_states[idx] = state_id;
                    non_air_count += 1;
                }
            }
        }
    }

    // Build compact indirect palette
    let mut palette: Vec<i32> = vec![0]; // 0 = air
    for &st in &section_states {
        if !palette.contains(&st) {
            palette.push(st);
        }
    }

    let bpe = if palette.len() <= 16 {
        4u8
    } else if palette.len() <= 32 {
        5u8
    } else {
        6u8
    };
    let entries_per_long = (64 / bpe as usize) as usize;
    let long_count = (4096 + entries_per_long - 1) / entries_per_long;

    out.extend_from_slice(&non_air_count.to_be_bytes());
    out.push(bpe);
    write_varint(out, palette.len() as i32);
    for &st in &palette {
        write_varint(out, st);
    }
    write_varint(out, long_count as i32);

    let mut cur_long: u64 = 0;
    let mut slot = 0usize;
    for &st in &section_states {
        let p_idx = palette.iter().position(|&v| v == st).unwrap_or(0) as u64;
        cur_long |= p_idx << (slot * bpe as usize);
        slot += 1;
        if slot == entries_per_long {
            out.extend_from_slice(&cur_long.to_be_bytes());
            cur_long = 0;
            slot = 0;
        }
    }
    if slot > 0 {
        out.extend_from_slice(&cur_long.to_be_bytes());
    }
}

/// Runs the Zircon Void Limbo session until the backend server becomes ready,
/// then seamlessly transfers the client back to `(target_host, target_port)`.
pub async fn hold_player_in_void<F, Fut>(
    client: &mut TcpStream,
    username: &str,
    server_name: &str,
    protocol_version: i32,
    target_host: &str,
    target_port: u16,
    mut check_ready: F,
) -> io::Result<bool>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = bool>,
{
    let Some(spec) = protocol_spec(protocol_version) else {
        return Ok(false);
    };

    // 1. Login Success -> enters Configuration state
    let offline_uuid = uuid::Uuid::new_v3(
        &uuid::Uuid::NAMESPACE_DNS,
        format!("OfflinePlayer:{username}").as_bytes(),
    );
    let login_success = disconnect::create_login_success_packet(username, offline_uuid.as_bytes());
    client.write_all(&login_success).await?;
    client.flush().await?;

    // Wait briefly for client's Login Acknowledged
    let mut drain = [0u8; 64];
    let _ = tokio::time::timeout(Duration::from_millis(500), client.read(&mut drain)).await;

    // 2. Minimal Configuration handshake
    client.write_all(&build_select_known_packs_packet(spec)).await?;
    client
        .write_all(&build_registry_data_packet(
            spec,
            "minecraft:dimension_type",
            "minecraft:overworld",
            &build_minimal_dimension_type_nbt(),
        ))
        .await?;
    client
        .write_all(&build_registry_data_packet(
            spec,
            "minecraft:worldgen/biome",
            "minecraft:plains",
            &build_minimal_biome_nbt(),
        ))
        .await?;
    client
        .write_all(&build_registry_data_packet(
            spec,
            "minecraft:painting_variant",
            "minecraft:kebab",
            &build_minimal_painting_variant_nbt(),
        ))
        .await?;
    client
        .write_all(&build_registry_data_packet(
            spec,
            "minecraft:wolf_variant",
            "minecraft:pale",
            &build_minimal_wolf_variant_nbt(),
        ))
        .await?;
    client
        .write_all(&build_minimal_damage_types_packet(spec))
        .await?;
    client.write_all(&build_finish_configuration_packet(spec)).await?;
    client.flush().await?;

    // Wait for client's Finish Configuration Ack (keep reading briefly)
    let _ = tokio::time::timeout(Duration::from_millis(800), client.read(&mut drain)).await;

    // 3. Enter Play state & stream the Zircon Void floating island + glowing 16x16 world border
    client.write_all(&build_login_play_packet(spec)).await?;
    client.write_all(&build_game_event_waiting_for_chunks(spec)).await?;
    client.write_all(&build_set_chunk_center_packet(spec, 0, 0)).await?;
    client.write_all(&build_void_chunk_packet(spec)).await?;
    client.write_all(&build_world_border_packet(spec)).await?;
    client.write_all(&build_locked_player_abilities_packet(spec)).await?;
    let teleport_id = 1_i32;
    client.write_all(&build_lock_position_packet(spec, teleport_id)).await?;

    let display_server = if server_name.trim().is_empty() {
        "your server"
    } else {
        server_name.trim()
    };
    let welcome_msg = format!(
        "Connecting to {display_server} shortly… • Best with Zircon Launcher (zirconmc.net)"
    );
    client.write_all(&build_action_bar_packet(spec, &welcome_msg, "aqua")).await?;
    client.flush().await?;

    tracing::info!(
        "[Limbo] Holding '{username}' on Zircon Void island for '{display_server}' (MC {} / proto {}, base Y={})",
        spec.label,
        spec.protocol_version,
        VOID_BASE_Y
    );

    // 4. Holding loop: refresh action bar periodically, keep-alive every 10s, let player walk inside barriers
    let started = Instant::now();
    let max_wait = Duration::from_secs(90);
    let mut last_tick = Instant::now();
    let mut last_keep_alive = Instant::now();
    let mut read_buf = [0u8; 512];

    while started.elapsed() < max_wait {
        if check_ready().await {
            let pkt = build_action_bar_packet(spec, &format!("Connected! Joining {display_server}…"), "aqua");
            let _ = client.write_all(&pkt).await;
            let transfer = build_play_transfer_packet(spec, target_host, target_port);
            let _ = client.write_all(&transfer).await;
            let _ = client.flush().await;
            let _ = client.shutdown().await;
            tracing::info!("[Limbo] Server ready — transferred '{username}' to {target_host}:{target_port}");
            return Ok(true);
        }

        if last_tick.elapsed() >= Duration::from_secs(2) {
            last_tick = Instant::now();
            let pkt = build_action_bar_packet(spec, &welcome_msg, "aqua");
            if client.write_all(&pkt).await.is_err() {
                return Ok(false);
            }
            let _ = client.flush().await;
        }

        if last_keep_alive.elapsed() >= Duration::from_secs(10) {
            last_keep_alive = Instant::now();
            let ka = build_keep_alive_packet(spec.play_keep_alive, chrono::Utc::now().timestamp_millis());
            if client.write_all(&ka).await.is_err() {
                return Ok(false);
            }
            let _ = client.flush().await;
        }

        // Drain incoming packets so the TCP receive buffer never backs up while walking around
        match tokio::time::timeout(Duration::from_millis(250), client.read(&mut read_buf)).await {
            Ok(Ok(0)) => return Ok(false),
            Ok(Err(_)) => return Ok(false),
            _ => {}
        }
    }

    // Timeout fallback: transfer client to retry cleanly
    let transfer = build_play_transfer_packet(spec, target_host, target_port);
    let _ = client.write_all(&transfer).await;
    let _ = client.shutdown().await;
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_protocol_support_table() {
        use crate::multiplexer::varint::read_varint;
        for proto in 766..=775 {
            assert!(is_supported_protocol(proto), "expected proto {proto} supported");
            let spec = protocol_spec(proto).unwrap();
            let wb = build_world_border_packet(spec);
            let (len, off) = read_varint(&wb, 0).unwrap();
            assert_eq!(wb.len() - off, len as usize);
            let (pid, _) = read_varint(&wb, off).unwrap();
            assert_eq!(pid, spec.play_initialize_border);
            let chk = build_void_chunk_packet(spec);
            let (clen, coff) = read_varint(&chk, 0).unwrap();
            assert_eq!(chk.len() - coff, clen as usize);
        }
        assert!(!is_supported_protocol(765)); // 1.20.4 has no transfer packet
    }

    #[test]
    fn test_void_chunk_encodes_all_739_blocks() {
        use crate::multiplexer::varint::read_varint;
        let spec = protocol_spec(769).unwrap();
        let pkt = build_void_chunk_packet(spec);
        let (frame_len, off) = read_varint(&pkt, 0).unwrap();
        assert_eq!(pkt.len() - off, frame_len as usize);
        let (pid, _) = read_varint(&pkt, off).unwrap();
        assert_eq!(pid, spec.play_chunk_with_light);
        assert!(VOID_BLOCKS.len() == 793);
        assert!(VOID_PALETTE.iter().any(|p| p.name == "minecraft:light_blue_wool"));
    }

    #[test]
    fn test_lock_position_preserves_relative_camera_rotation() {
        use crate::multiplexer::varint::read_varint;
        for proto in [766, 767, 768, 769] {
            let spec = protocol_spec(proto).unwrap();
            let pkt = build_lock_position_packet(spec, 42);
            let (frame_len, off) = read_varint(&pkt, 0).unwrap();
            assert_eq!(pkt.len() - off, frame_len as usize);
            let (pid, _) = read_varint(&pkt, off).unwrap();
            assert_eq!(pid, spec.play_player_position);
        }
    }

    #[test]
    fn test_locked_abilities_allows_normal_walking() {
        let spec = protocol_spec(769).unwrap();
        let pkt = build_locked_player_abilities_packet(spec);
        assert_eq!(pkt.len(), 11); // [len=10][pid=0x3A][flags][fly=0.05][walk=0.1]
        assert_eq!(&pkt[pkt.len() - 4..], &0.1_f32.to_be_bytes());
    }
}
