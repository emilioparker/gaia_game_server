use crate::hero::hero_command::HeroCommand;
use crate::hero::hero_command::HeroCommandInfo;
use crate::gaia_mpsc::GaiaSender;

pub async fn process(player_id:u16, channel_player_tx : &GaiaSender<HeroCommand>)
{
    let command = HeroCommand
    {
        hero_id: player_id,
        info: HeroCommandInfo::Disconnect()
    };

    cli_log::info!("got a command {:?}", command);
    channel_player_tx.send(command).await.unwrap();
}