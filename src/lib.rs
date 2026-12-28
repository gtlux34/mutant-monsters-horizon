//! Native integration boundary; gameplay state modules deliberately do not depend on the engine.
use mod_api::Hooks;

pub mod zombie;
pub mod combat;
mod renderer;
mod creeper_renderer;
mod revival_bridge;
mod animation_sync;
mod slam_bridge;
use std::sync::Arc;

#[derive(Default)]
struct MutantMonsters { revival: revival_bridge::RevivalBridge, slam: slam_bridge::SlamBridge, hammer:hammer_bridge::HammerBridge, creeper:creeper_bridge::CreeperBridge }

#[mod_api::horizon_mod]
impl Hooks for MutantMonsters {
    fn register(&self,r:&mut dyn mod_api::Registrar,_:&mod_api::RegistrationContext){animation_sync::register(r);creeper_visual::register(r);}
    fn client_tick_post(&self,host:&mut dyn mod_api::ClientHost,_:&mut mod_api::ClientTickPostEvent){animation_sync::tick(host);creeper_visual::tick(host);}
    fn client_level_unload(&self,_:&mut dyn mod_api::ClientHost,_:&mut mod_api::ClientLevelUnloadEvent<'_>){animation_sync::clear();creeper_visual::clear();}
    fn player_start_tracking(&self,host:&mut dyn mod_api::ServerHost,event:&mut mod_api::PlayerStartTrackingEvent<'_>){self.revival.on_tracking(host,event);self.slam.tracking(host,event);self.creeper.tracking(host,event);}
    fn player_stop_tracking(&self,host:&mut dyn mod_api::ServerHost,event:&mut mod_api::PlayerStopTrackingEvent<'_>){
        if event.kind=="mutantmonsters:mutant_creeper"{if let Some(p)=host.player(event.player){creeper_visual::send(host,p,event.entity,false,0,0);}}
        if event.kind=="mutantmonsters:mutant_zombie"{if let Some(p)=host.player(event.player){animation_sync::send_player(host,p,event.entity,0);animation_sync::send_slam_player(host,p,event.entity,0);animation_sync::send_roar_player(host,p,event.entity,0);animation_sync::send_throw_player(host,p,event.entity,None);}}
    }
    fn use_item_on_block(&self,host:mod_api::HostSide,event:&mut mod_api::UseItemOnBlockEvent<'_>)->mod_api::Flow{self.hammer.use_on(host,event)}
    fn living_incoming_damage(&self,_:&mut dyn mod_api::LevelRandomHost,event:&mut mod_api::LivingIncomingDamageEvent<'_>)->mod_api::Flow{let result=self.creeper.incoming(event);if matches!(result,mod_api::Flow::Cancel){return result;}self.slam.incoming(event)}
    fn living_damage_post(&self,_:&mut dyn mod_api::LevelRandomHost,event:&mut mod_api::LivingDamagePostEvent<'_>){self.creeper.damaged(event);}
    fn entity_struck_by_lightning(&self,host:&mut dyn mod_api::ServerHost,event:&mut mod_api::EntityStruckByLightningEvent)->mod_api::Flow{self.creeper.lightning(host,event)}
    fn explosion_start(&self,_:&mut dyn mod_api::ServerHost,event:&mut mod_api::ExplosionStartEvent<'_>)->mod_api::Flow{self.creeper.prevent_vanilla(event)}
    fn entity_leave_level(&self,_:&mut dyn mod_api::ServerHost,event:&mut mod_api::EntityLeaveLevelEvent<'_>){self.slam.leave(event);self.creeper.leave(event);}
    fn living_death(&self, host:&mut dyn mod_api::ServerHost, event:&mut mod_api::LivingDeathEvent<'_>)->mod_api::Flow {
        self.revival.on_death(host,event)
    }
    fn entity_join_level(&self, host:&mut dyn mod_api::ServerHost, event:&mut mod_api::EntityJoinLevelEvent<'_>)->mod_api::Flow {
        self.slam.join(host,event);self.creeper.join(host,event);self.revival.on_join(host,event)
    }
    fn server_tick(&self, host:&mut dyn mod_api::ServerHost, event:&mut mod_api::ServerTickEvent<'_>) {
        self.revival.tick(host,event);self.slam.tick(host,event);self.hammer.tick(host,event);self.creeper.tick(host,event);
    }
    fn register_entity_renderers(&self, _: &mod_api::RegistrationContext, event: &mut mod_api::RegisterEntityRenderersEvent<'_>) {
        event.renderers.register("mutantmonsters:mutant_zombie".into(), Arc::new(renderer::ZombieRenderer));
        event.renderers.register("mutantmonsters:mutant_creeper".into(), Arc::new(creeper_renderer::CreeperRenderer));
    }
}

mod roar;


mod roar_bridge;

mod throw_attack;


mod throw_bridge;

mod hammer_bridge;


mod creeper_bridge;


mod creeper_visual;

