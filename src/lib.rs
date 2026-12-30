//! Native integration boundary; gameplay state modules deliberately do not depend on the engine.
use mod_api::Hooks;

pub mod zombie;
pub mod combat;
mod renderer;
mod snow_golem_renderer;mod spider_pig_renderer;mod spider_pig;
mod spider_pig_ride;mod minion_tracker;mod natural_spawns;mod game_config;mod rewards;mod minion_fuse;mod kept_geometry;mod chemical_x;mod creeper_shard;mod skull_spirit_particle;mod snow_golem;mod snow_golem_environment;
mod creeper_renderer;
mod skeleton_renderer;
mod enderman_renderer;
mod enderman_bridge;
mod enderman_melee;
mod enderman_special;
mod ender_hand;mod ender_blocks;mod ender_block_visual;mod ender_clones;mod ender_clone_renderer;mod ender_death;mod ender_fragments;
mod skeleton_bridge;
mod skeleton_visual;
mod skeleton_arrow;
mod skeleton_arrow_visual;
mod skeleton_parts;
mod skeleton_armor;
mod revival_bridge;
mod animation_sync;
mod slam_bridge;
use std::sync::Arc;

#[derive(Default)]
struct MutantMonsters { revival: revival_bridge::RevivalBridge, slam: slam_bridge::SlamBridge, hammer:hammer_bridge::HammerBridge, creeper:creeper_bridge::CreeperBridge,minion:minion_bridge::MinionBridge,creeper_death:creeper_death::CreeperDeath,eggs:egg_bridge::EggBridge,skeleton:skeleton_bridge::SkeletonBridge,arrows:skeleton_arrow::ArrowBridge,bones:skeleton_parts::BodyParts,enderman:enderman_bridge::EndermanBridge,ender_melee:enderman_melee::Melee,ender_special:enderman_special::Specials,ender_clones:ender_clones::Clones,ender_death:ender_death::Deaths,ender_fragments:ender_fragments::Fragments,ender_blocks:ender_blocks::Blocks,snow:snow_golem::Golems,pigs:spider_pig::Pigs,chemical:chemical_x::Chemical,shard:creeper_shard::Shard }

#[mod_api::horizon_mod]
impl Hooks for MutantMonsters {
    fn register(&self,r:&mut dyn mod_api::Registrar,_:&mod_api::RegistrationContext){animation_sync::register(r);creeper_visual::register(r);skeleton_visual::register(r);skeleton_arrow_visual::register(r);enderman_bridge::register(r);enderman_melee::register(r);enderman_special::register(r);ender_clones::register(r);ender_death::register(r);ender_fragments::register(r);ender_block_visual::register(r);snow_golem::register(r);spider_pig::register(r);spider_pig_ride::register(r);minion_tracker::register(r);chemical_x::register(r);creeper_shard::register(r);minion_fuse::register(r);}
    fn client_tick_post(&self,host:&mut dyn mod_api::ClientHost,_:&mut mod_api::ClientTickPostEvent){animation_sync::tick(host);creeper_visual::tick(host);skeleton_visual::tick(host);skeleton_arrow_visual::tick(host);enderman_melee::client_tick(host);enderman_special::client_tick(host);ender_death::client_tick(host);ender_block_visual::tick(host);snow_golem::client_tick(host);spider_pig::client_tick(host);spider_pig_ride::client_tick(host);minion_tracker::client_tick(host);minion_fuse::tick(host);renderer::prepare_kept(host);minion_renderer::prepare_kept(host);creeper_renderer::prepare_kept(host);ender_clone_renderer::prepare_kept(host);enderman_renderer::prepare_kept(host);spider_pig_renderer::prepare_kept(host);snow_golem_renderer::prepare_kept(host);skeleton_renderer::prepare_kept(host);chemical_x::client_tick(host);}
    fn client_level_unload(&self,_:&mut dyn mod_api::ClientHost,_:&mut mod_api::ClientLevelUnloadEvent<'_>){animation_sync::clear();creeper_visual::clear();skeleton_visual::clear();skeleton_arrow_visual::clear();enderman_bridge::clear();enderman_melee::clear();enderman_special::clear();ender_clones::clear();ender_death::clear();ender_block_visual::clear();snow_golem::clear();spider_pig::clear();chemical_x::clear();minion_fuse::clear();minion_tracker::clear();}
    fn player_start_tracking(&self,host:&mut dyn mod_api::ServerHost,event:&mut mod_api::PlayerStartTrackingEvent<'_>){self.revival.on_tracking(host,event);self.slam.tracking(host,event);self.creeper.tracking(host,event);self.minion.tracking(host,event);self.creeper_death.tracking(host,event);self.eggs.tracking(host,event);self.skeleton.tracking(host,event);self.arrows.tracking(host,event);self.enderman.tracking(host,event);self.ender_melee.tracking(host,event);self.ender_special.tracking(host,event);self.ender_clones.tracking(host,event);self.ender_death.tracking(host,event);self.ender_blocks.tracking(host,event);self.snow.tracking(host,event);self.pigs.tracking(host,event);}
    fn player_stop_tracking(&self,host:&mut dyn mod_api::ServerHost,event:&mut mod_api::PlayerStopTrackingEvent<'_>){self.arrows.stop_tracking(host,event);self.ender_blocks.stop_tracking(host,event);self.snow.stop_tracking(host,event);self.pigs.stop_tracking(host,event);if event.kind==enderman_bridge::KIND{if let Some(p)=host.player(event.player){enderman_bridge::send(host,p,event.entity,0);enderman_melee::send(host,p,event.entity,0,0);enderman_special::send(host,p,event.entity,0,0);ender_clones::send(host,p,event.entity,false);ender_death::send(host,p,event.entity,0);}}
        if event.kind=="mutantmonsters:mutant_creeper"||event.kind==minion_bridge::KIND||event.kind==egg_bridge::KIND{if let Some(p)=host.player(event.player){if event.kind==minion_bridge::KIND{minion_fuse::send(host,p,event.entity,0);}creeper_visual::send(host,p,event.entity,false,0,0);}}
        if event.kind=="mutantmonsters:mutant_zombie"{if let Some(p)=host.player(event.player){animation_sync::send_player(host,p,event.entity,0);animation_sync::send_slam_player(host,p,event.entity,0);animation_sync::send_roar_player(host,p,event.entity,0);animation_sync::send_throw_player(host,p,event.entity,None);}}
    }
    fn register_configs(&self,_:mod_api::HostSide,e:&mut mod_api::RegisterConfigsEvent){game_config::register(e);}
    fn config_loading(&self,_:mod_api::HostSide,e:&mut mod_api::ConfigLoadingEvent){game_config::load(e.config);}
    fn config_reloading(&self,_:mod_api::HostSide,e:&mut mod_api::ConfigReloadingEvent){game_config::load(e.config);}
    fn config_unloading(&self,_:&mut dyn mod_api::ServerHost,e:&mut mod_api::ConfigUnloadingEvent){game_config::unload(e.config);}
    fn potential_spawns(&self,h:&dyn mod_api::Host,e:&mut mod_api::PotentialSpawnsEvent)->mod_api::Flow{natural_spawns::potential(h,e)}
    fn entity_mount(&self,host:&mut dyn mod_api::ServerHost,event:&mut mod_api::EntityMountEvent)->mod_api::Flow{self.pigs.mount(host,event)}
    fn entity_interact(&self,mut host:mod_api::HostSide,event:&mut mod_api::EntityInteractEvent<'_>)->Option<mod_api::InteractionResult>{if event.stack.is_some_and(|_|true){let result=self.chemical.interact(host.reborrow(),event);if result.is_some(){return result;}}if event.kind==spider_pig::KIND{self.pigs.interact(host,event)}else if event.kind==snow_golem::KIND{self.snow.interact(host,event)}else if event.kind==ender_blocks::PROJ{self.ender_blocks.player_interact(host,event)}else if event.kind==ender_fragments::KIND{self.ender_fragments.interact(host,event)}else if skeleton_parts::is_bone(event.kind){self.bones.interact(host,event)}else if event.kind==egg_bridge::KIND{Some(mod_api::InteractionResult::SuccessServer)}else{self.minion.interact(host,event)}}
    fn use_item_on_block(&self,mut host:mod_api::HostSide,event:&mut mod_api::UseItemOnBlockEvent<'_>)->mod_api::Flow{let r=self.shard.use_on(host.reborrow(),event);if matches!(r,mod_api::Flow::Cancel){return r;}let r=self.chemical.use_on(host.reborrow(),event);if matches!(r,mod_api::Flow::Cancel){return r;}if event.click.stack.is_some_and(|_|true){match host{mod_api::HostSide::Server(h)=>{if event.click.stack.is_some_and(|s|s.item().id(h)==ender_hand::ITEM){return ender_hand::use_on(mod_api::HostSide::Server(h),event,&self.ender_blocks);}return self.hammer.use_on(mod_api::HostSide::Server(h),event);},mod_api::HostSide::Client(h)=>return self.hammer.use_on(mod_api::HostSide::Client(h),event)}}self.hammer.use_on(host,event)}
    fn item_toss(&self,host:&mut dyn mod_api::ServerHost,event:&mut mod_api::ItemTossEvent)->mod_api::Flow{self.ender_fragments.toss(host,event)}
    fn right_click_item(&self,mut host:mod_api::HostSide,event:&mut mod_api::RightClickItemEvent)->mod_api::Flow{let r=self.shard.right_click(host.reborrow(),event);if matches!(r,mod_api::Flow::Cancel){return r;}let r=self.chemical.right_click(host.reborrow(),event);if matches!(r,mod_api::Flow::Cancel){return r;}ender_hand::right_click(host,event)}
    fn ender_entity_teleport(&self,_:&dyn mod_api::LoopContext,event:&mut mod_api::EnderEntityTeleportEvent)->mod_api::Flow{self.ender_special.native_teleport(event)}
    fn living_incoming_damage(&self,_:&mut dyn mod_api::LevelRandomHost,event:&mut mod_api::LivingIncomingDamageEvent<'_>)->mod_api::Flow{if let Some(r)=self.eggs.incoming(event){return r;}if let Some(r)=self.chemical.incoming(event){return r;}if let Some(r)=self.ender_death.incoming(event){return r;}if let Some(r)=self.ender_fragments.incoming(event){return r;}let result=self.creeper.incoming(event);if matches!(result,mod_api::Flow::Cancel){return result;}let r=self.minion.incoming(event);if matches!(r,mod_api::Flow::Cancel){return r;}let r=self.skeleton.incoming(event);if matches!(r,mod_api::Flow::Cancel){return r;}if event.source.causing>0&&event.source.damage_type=="minecraft:mob_attack"&&self.ender_blocks.busy(event.source.causing as u32){return mod_api::Flow::Cancel;}if let Some(r)=self.ender_clones.incoming(event,&self.ender_special,&self.ender_melee,&self.ender_blocks){return r;}if let Some(r)=self.ender_special.incoming(event,&self.ender_melee,&self.ender_blocks){return r;}let r=self.ender_melee.incoming(event,&self.ender_blocks,&self.enderman);if matches!(r,mod_api::Flow::Cancel){return r;}self.slam.incoming(event)}
    fn living_experience_drop(&self,_:&mut dyn mod_api::ServerHost,e:&mut mod_api::LivingExperienceDropEvent)->mod_api::Flow{rewards::xp(e)}
    fn living_drops(&self,h:&mut dyn mod_api::ServerHost,e:&mut mod_api::LivingDropsEvent)->mod_api::Flow{rewards::drops(h,e)}
    fn living_damage_post(&self,_:&mut dyn mod_api::LevelRandomHost,event:&mut mod_api::LivingDamagePostEvent<'_>){rewards::record(event);self.creeper.damaged(event);self.minion.damaged(event);self.arrows.damaged(event);self.ender_special.damaged(event);self.ender_clones.damaged(event);self.pigs.damaged(event);self.eggs.damaged(event);}
    fn projectile_impact(&self,host:&mut dyn mod_api::ServerHost,event:&mut mod_api::ProjectileImpactEvent<'_>)->mod_api::Flow{let r=self.snow.impact(host,event);if matches!(r,mod_api::Flow::Cancel){return r;}self.arrows.impact(host,event)}
    fn living_fall(&self,_:&dyn mod_api::LoopContext,e:&mut mod_api::LivingFallEvent)->mod_api::Flow{self.minion.fall(e);mod_api::Flow::Continue}
    fn entity_struck_by_lightning(&self,host:&mut dyn mod_api::ServerHost,event:&mut mod_api::EntityStruckByLightningEvent)->mod_api::Flow{self.minion.lightning(host,event.entity);self.creeper.lightning(host,event)}
    fn explosion_detonate(&self,host:&mut dyn mod_api::ServerHost,event:&mut mod_api::ExplosionDetonateEvent){self.minion.detonate(host,event);self.chemical.detonate(host,event);self.shard.detonate(host,event);}
    fn explosion_start(&self,_:&mut dyn mod_api::ServerHost,event:&mut mod_api::ExplosionStartEvent<'_>)->mod_api::Flow{let r=self.creeper.prevent_vanilla(event);if matches!(r,mod_api::Flow::Cancel){return r;}self.minion.prevent_vanilla(event)}
    fn entity_leave_level(&self,_:&mut dyn mod_api::ServerHost,event:&mut mod_api::EntityLeaveLevelEvent<'_>){self.slam.leave(event);self.creeper.leave(event);self.minion.leave(event);self.creeper_death.leave(event);self.eggs.leave(event);self.skeleton.leave(event);self.bones.leave(event);self.enderman.leave(event);self.ender_melee.leave(event);self.ender_special.leave(event);self.ender_clones.leave(event);self.ender_death.leave(event);self.ender_fragments.leave(event);self.ender_blocks.leave(event);self.snow.leave(event);self.pigs.leave(event);self.chemical.leave(event);}
    fn living_death(&self, host:&mut dyn mod_api::ServerHost, event:&mut mod_api::LivingDeathEvent<'_>)->mod_api::Flow {
        let re=self.eggs.death(host,event);if matches!(re,mod_api::Flow::Cancel){return re;}let rp=self.pigs.death(host,event);if matches!(rp,mod_api::Flow::Cancel){return rp;}if event.kind=="mutantmonsters:mutant_creeper"{let charged=self.creeper.is_charged(event.entity);self.creeper.stop_actions(event.entity);return self.creeper_death.death(host,event,charged);}
        if event.kind==enderman_bridge::KIND{return self.ender_death.death(host,event);}if event.kind==skeleton_bridge::KIND{return mod_api::Flow::Continue;}
        self.revival.on_death(host,event)
    }
    fn living_death_post(&self,host:&mut dyn mod_api::ServerHost,event:&mut mod_api::LivingDeathPostEvent<'_>){self.skeleton.death_post(host,event);}
    fn entity_join_level(&self, host:&mut dyn mod_api::ServerHost, event:&mut mod_api::EntityJoinLevelEvent<'_>)->mod_api::Flow {
        self.slam.join(host,event);self.creeper.join(host,event);self.minion.join(host,event);self.creeper_death.join(host,event);self.eggs.join(host,event);self.skeleton.join(host,event);self.arrows.join(host,event);self.bones.join(host,event);self.enderman.join(host,event);self.ender_melee.join(host,event);self.ender_special.join(host,event);self.ender_clones.join(host,event);self.ender_death.join(host,event);self.ender_fragments.join(host,event);self.ender_blocks.join(host,event);self.snow.join(host,event);self.pigs.join(host,event);self.chemical.join(host,event);self.revival.on_join(host,event)
    }
    fn server_stopped(&self,_:&mut dyn mod_api::ServerHost,_:&mut mod_api::ServerStoppedEvent){creeper_shard::clear();rewards::clear_credit();}
    fn server_tick(&self, host:&mut dyn mod_api::ServerHost, event:&mut mod_api::ServerTickEvent<'_>) {
        if matches!(event.phase,mod_api::ServerTickPhase::ServerTickEnd{world_running:true}){rewards::tick(host);}self.revival.tick(host,event);self.slam.tick(host,event);self.hammer.tick(host,event);self.creeper_death.tick(host,event);self.creeper.tick(host,event);self.minion.tick(host,event);self.eggs.tick(host,event);self.skeleton.tick(host,event);self.arrows.tick(host,event);self.bones.tick(host,event);self.enderman.tick(host,event);self.ender_melee.tick(host,event);self.ender_blocks.tick(host,event,&self.ender_special,&self.ender_melee,&self.ender_clones);self.ender_clones.tick(host,event,&self.ender_special,&self.ender_melee,&self.ender_blocks);self.ender_special.tick(host,event,&self.ender_melee,&self.ender_clones,&self.ender_blocks);self.ender_death.tick(host,event,&self.ender_fragments);self.ender_fragments.tick(host,event);self.snow.tick(host,event,&self.ender_blocks);self.pigs.tick(host,event);self.chemical.tick(host,event);self.shard.tick(host,event);
    }
    fn screen_render_post(&self,h:&dyn mod_api::ClientHost,e:&mut mod_api::ScreenRenderPostEvent){minion_tracker::render(h,e);}
    fn screen_mouse_button_pressed_pre(&self,h:&dyn mod_api::ClientHost,e:&mut mod_api::ScreenMouseButtonPressedPreEvent)->mod_api::Flow{minion_tracker::mouse(h,e)}
    fn screen_mouse_button_released_pre(&self,h:&dyn mod_api::ClientHost,e:&mut mod_api::ScreenMouseButtonReleasedPreEvent)->mod_api::Flow{minion_tracker::release(h,e)}
    fn screen_mouse_dragged_pre(&self,h:&dyn mod_api::ClientHost,e:&mut mod_api::ScreenMouseDraggedPreEvent)->mod_api::Flow{minion_tracker::drag(h,e)}
    fn screen_key_pressed_pre(&self,h:&dyn mod_api::ClientHost,e:&mut mod_api::ScreenKeyPressedPreEvent)->mod_api::Flow{minion_tracker::key(h,e)}
    fn screen_char_typed_pre(&self,h:&dyn mod_api::ClientHost,e:&mut mod_api::ScreenCharTypedPreEvent)->mod_api::Flow{minion_tracker::typed(h,e)}
    fn screen_action_pre(&self,h:&dyn mod_api::ClientHost,e:&mut mod_api::ScreenActionPreEvent)->mod_api::Flow{minion_tracker::action(h,e)}
    fn render_player_post(&self,host:&dyn mod_api::ClientHost,event:&mut mod_api::RenderPlayerPostEvent<'_>){skeleton_armor::render(host,event)}
    fn render_non_living_pre(&self,_:&dyn mod_api::ClientHost,event:&mut mod_api::RenderNonLivingPreEvent<'_>)->mod_api::Flow{skeleton_arrow_visual::render(event)}
    fn register_particle_providers(&self,_:&mod_api::RegistrationContext,event:&mut mod_api::RegisterParticleProvidersEvent){skull_spirit_particle::register(event);}
    fn register_particle_groups(&self,_:&mod_api::RegistrationContext,event:&mut mod_api::RegisterParticleGroupsEvent){skull_spirit_particle::group(event.groups);}
    fn register_entity_renderers(&self, _: &mod_api::RegistrationContext, event: &mut mod_api::RegisterEntityRenderersEvent<'_>) {
        event.renderers.register(chemical_x::BOTTLE.into(),Arc::new(chemical_x::BottleRenderer));event.renderers.register(chemical_x::SPIRIT.into(),Arc::new(chemical_x::SpiritRenderer));
        event.renderers.register(spider_pig_renderer::KIND.into(),Arc::new(spider_pig_renderer::SpiderPigRenderer));
        event.renderers.register(snow_golem_renderer::KIND.into(),Arc::new(snow_golem_renderer::SnowGolemRenderer));
        event.renderers.register("mutantmonsters:mutant_zombie".into(), Arc::new(renderer::ZombieRenderer));
        event.renderers.register("mutantmonsters:mutant_creeper".into(), Arc::new(creeper_renderer::CreeperRenderer));
        event.renderers.register("mutantmonsters:mutant_skeleton".into(),Arc::new(skeleton_renderer::SkeletonRenderer));event.renderers.register("mutantmonsters:mutant_enderman".into(),Arc::new(enderman_renderer::EndermanRenderer));
        event.renderers.register(ender_blocks::PROJ.into(),Arc::new(ender_block_visual::ProjectileRenderer));event.renderers.register(ender_fragments::KIND.into(),Arc::new(ender_fragments::FragmentRenderer));event.renderers.register(ender_clones::KIND.into(),Arc::new(ender_clone_renderer::CloneRenderer));event.renderers.register(minion_bridge::KIND.into(),Arc::new(minion_renderer::MinionRenderer));
        event.renderers.register(egg_bridge::KIND.into(),Arc::new(egg_bridge::EggRenderer));skeleton_parts::register_renderers(event);
    }
}

mod roar;


mod roar_bridge;

mod throw_attack;


mod throw_bridge;

mod hammer_bridge;


mod creeper_bridge;


mod creeper_visual;


mod creeper_actions;

mod minion_bridge;
mod minion_renderer;


mod creeper_death;
mod egg_bridge;




























