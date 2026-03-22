use rand::Rng;
use rose_file_readers::{StbFile, VirtualFilesystem};
use std::sync::Arc;

use rose_data::{EquipmentItem, ItemDatabase, ItemType, NpcDatabase, NpcId, StackableItem, ZoneId};
use rose_data_irose::decode_item_base1000;
use rose_game_common::{
    components::{AbilityValues, DroppedItem, Money},
    data::DropTable,
};

pub struct DropTableData {
    item_database: Arc<ItemDatabase>,
    npc_database: Arc<NpcDatabase>,

    columns: usize,
    drop_table: Vec<i32>,
}

impl DropTable for DropTableData {
    fn get_columns(&self) -> usize {
        self.columns
    }

    fn get_drop(
        &self,
        world_drop_item_rate: i32,
        world_drop_money_rate: i32,
        npc_id: NpcId,
        zone_id: ZoneId,
        level_difference: i32,
        ability_values: &AbilityValues,
    ) -> Option<DroppedItem> {
        let level_difference = level_difference.max(0);
        if level_difference > 10 {
            return None;
        }

        let npc_data = self.npc_database.get_npc(npc_id);
        let npc_drop_item_rate = npc_data.map_or(0, |n| n.drop_item_rate);
        let npc_drop_money_rate = npc_data.map_or(0, |n| n.drop_money_rate);
        let npc_level = npc_data.map_or(0, |n| n.level);

        let mut rng = rand::thread_rng();
        let drop_var = ((world_drop_item_rate as f32 + npc_drop_item_rate as f32
            - rng.gen_range::<i32, _>(1..=100) as f32
            - (level_difference as f32 + 16.0) * 3.5
            - 10.0
            + ability_values.get_drop_rate() as f32)
            * 0.38) as i32;

        if drop_var <= 0 {
            return None;
        }

        if rng.gen_range(1..=100) <= npc_drop_money_rate {
            let amount =
                ((npc_level + 20) * (npc_level + drop_var + 40) * world_drop_money_rate) / 3200;
            if amount <= 0 {
                return None;
            }

            return Some(Money(amount as i64).into());
        }

        let drop_table_row = if rng.gen_range(1..=100) <= npc_drop_item_rate {
            npc_data.map_or(zone_id.get() as usize, |n| n.drop_table_index as usize)
        } else {
            zone_id.get() as usize
        };
        let drop_table_column = rng.gen_range(0..drop_var.min(30)) as usize;
        let mut drop_value = self
            .lookup_drop(drop_table_row, drop_table_column)
            .unwrap_or(0);
        if (1..=4).contains(&drop_value) {
            let drop_table_column = (26 + drop_value * 5 + rng.gen_range(0..5)) as usize;
            drop_value = self
                .lookup_drop(drop_table_row, drop_table_column)
                .unwrap_or(0);
        }

        let item_reference = decode_item_base1000(drop_value as usize)?;
        let item_data = self.item_database.get_base_item(item_reference);
        let item_durability = item_data.map(|x| x.durability).unwrap_or(0);

        match item_reference.item_type {
            ItemType::Face
            | ItemType::Head
            | ItemType::Body
            | ItemType::Hands
            | ItemType::Feet
            | ItemType::Back
            | ItemType::Jewellery
            | ItemType::Weapon
            | ItemType::SubWeapon => {
                let item_rare_type = item_data.map(|x| x.rare_type).unwrap_or(0);
                let mut item = EquipmentItem::new(item_reference, item_durability)?;

                match item_rare_type {
                    3 => {
                        item.gem = 100 + rng.gen_range(0..=40);
                    }
                    2 => {
                        item.has_socket = true;
                        item.is_appraised = true;
                    }
                    1 => {
                        let item_quality = item_data.map(|x| x.quality).unwrap_or(0);
                        if item_quality + 60 > rng.gen_range(0..400) {
                            item.has_socket = true;
                            item.is_appraised = true;
                        }
                    }
                    0 => {
                        if item.item.item_type != ItemType::Jewellery {
                            item.gem =
                                ability_values.get_drop_gem(npc_level, npc_drop_item_rate, None);
                            item.is_appraised = item.gem != 0;
                        }
                    }
                    _ => {}
                }

                let durability = ((item_durability as f32
                    * (npc_level as f32 * 0.3 + npc_drop_item_rate as f32 * 2.0 + 320.0)
                    * 0.5)
                    / rng.gen_range::<i32, _>(201..=300) as f32)
                    as i32;
                item.durability = durability.clamp(0, 100) as u8;

                let life = ((npc_drop_item_rate + 200) * 80) / rng.gen_range(31..=130);
                item.life = life.clamp(0, 1000) as u16;

                if matches!(
                    item_reference.item_type,
                    ItemType::Weapon
                        | ItemType::SubWeapon
                        | ItemType::Head
                        | ItemType::Body
                        | ItemType::Hands
                        | ItemType::Feet
                ) {
                    let item_grade =
                        ability_values.get_drop_grade(npc_level, npc_drop_item_rate, None) as i32;
                    item.grade = item_grade.clamp(0, 3) as u8;
                }

                Some(item.into())
            }
            ItemType::Vehicle => {
                EquipmentItem::new(item_reference, item_durability).map(Into::into)
            }
            ItemType::Consumable => StackableItem::new(item_reference, 1).map(Into::into),
            ItemType::Gem | ItemType::Material | ItemType::Quest => {
                let quantity = (1
                    + ((npc_level + 10) / 9
                        + rng.gen_range(1..=20)
                        + ability_values.get_drop_rate())
                        / (drop_var + 4)) as u32;
                StackableItem::new(item_reference, quantity.min(10)).map(Into::into)
            }
        }
    }

    fn lookup_drop(&self, row: usize, column: usize) -> Option<i32> {
        self.drop_table.get(row * self.columns + column).cloned()
    }
}

pub fn get_drop_table(
    vfs: &VirtualFilesystem,
    item_database: Arc<ItemDatabase>,
    npc_database: Arc<NpcDatabase>,
) -> Option<Box<impl DropTable + Send + Sync>> {
    let stb = vfs
        .read_file::<StbFile, _>("3DDATA/STB/ITEM_DROP.STB")
        .ok()?;
    let rows = stb.rows();
    let columns = stb.columns();
    let mut drop_table = Vec::with_capacity(rows * columns);

    for y in 0..rows {
        for x in 0..columns {
            drop_table.push(stb.get_int(y, x));
        }
    }

    Some(Box::new(DropTableData {
        item_database,
        npc_database,
        columns,
        drop_table,
    }))
}
