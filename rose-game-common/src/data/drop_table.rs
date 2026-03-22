use rose_data::{NpcId, ZoneId};

use crate::components::{AbilityValues, DroppedItem};

pub trait DropTable {
    fn get_columns(&self) -> usize;

    #[allow(clippy::too_many_arguments)]
    fn get_drop(
        &self,
        world_drop_item_rate: i32,
        world_drop_money_rate: i32,
        npc_id: NpcId,
        zone_id: ZoneId,
        level_difference: i32,
        ability_values: &AbilityValues,
    ) -> Option<DroppedItem>;

    fn lookup_drop(&self, row: usize, column: usize) -> Option<i32>;
}
