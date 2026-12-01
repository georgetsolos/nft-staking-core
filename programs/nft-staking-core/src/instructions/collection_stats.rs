use anchor_lang::prelude::*;

use mpl_core::{
    fetch_collection_plugin,
    instructions::UpdateCollectionPluginV1CpiBuilder,
    types::{Attributes, Plugin, PluginAuthority, PluginType},
};

use crate::{constants::*, error::StakingError};

pub fn update_collection_stats<'info>(
    core_program: &AccountInfo<'info>,
    collection: &AccountInfo<'info>,
    payer: &AccountInfo<'info>,
    config: &AccountInfo<'info>,
    system_program: &AccountInfo<'info>,
    new_total: u64,
    signer_seeds: &[&[&[u8]]],
) -> Result<()> {
    let (authority, mut attributes, _) =
        fetch_collection_plugin::<Attributes>(collection, PluginType::Attributes)
            .map_err(|_| error!(StakingError::InvalidCollectionStats))?;

    require!(
        authority
            == PluginAuthority::Address {
                address: *config.key,
            },
        StakingError::InvalidPluginAuthority
    );

    let attribute = attributes
        .attribute_list
        .iter_mut()
        .find(|attribute| attribute.key == TOTAL_STAKED_ATTRIBUTE)
        .ok_or(StakingError::InvalidCollectionStats)?;

    attribute.value = new_total.to_string();

    UpdateCollectionPluginV1CpiBuilder::new(core_program)
        .collection(collection)
        .payer(payer)
        .authority(Some(config))
        .system_program(system_program)
        .plugin(Plugin::Attributes(attributes))
        .invoke_signed(signer_seeds)?;

    msg!("Collection total_staked: {}", new_total);

    Ok(())
}
