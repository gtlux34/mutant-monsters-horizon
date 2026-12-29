//! Creeper Minion Tracker: server owns the options; native widgets are scoped to this screen.
use mod_api::*;use mod_api::client::widgets::{Button,Outcome,TextField,WidgetId,Widgets};
use std::sync::{Arc,Mutex,OnceLock};
pub const ITEM:&str="mutantmonsters:creeper_minion_tracker";
const MOD:&str="mutantmonsters";const OPEN:&str="mutantmonsters:tracker_open";const CHANGE:&str="mutantmonsters:tracker_change";
pub const NO_BLOCKS:&str="mm_minion_no_blocks";pub const SHOULDER:&str="mm_minion_shoulder";
const KIND:&str=crate::minion_bridge::KIND;
fn owner(h:&dyn ServerHost,e:EntityRef,p:PlayerRef)->bool{e.tags(h).unwrap_or_default().iter().any(|s|s==&format!("{}{:032x}",crate::minion_bridge::OWNER,p.uuid()))}
fn held(h:&dyn ServerHost,p:PlayerRef)->bool{p.selected_slot(h).and_then(|i|p.inventory_slots(h)?.into_iter().find(|(s,_)|*s==i as u32).map(|(_,s)|s.item().id(h)==ITEM)).unwrap_or(false)}
fn nearby(h:&dyn ServerHost,e:EntityRef,p:PlayerRef)->bool{if e.level(h)!=p.entity().level(h)||e.is_alive(h)!=Some(true){return false;}match(e.position(h),p.entity().position(h)){(Some(a),Some(b))=>(a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)+(a[2]-b[2]).powi(2)<=64.,_=>false}}
fn tag(h:&mut dyn ServerHost,e:EntityRef,k:&str,v:bool){if v{e.add_tag(h,k);}else{e.remove_tag(h,k);}}
#[derive(Clone,Debug)]struct State{id:u32,hp:f32,max:f32,radius:u8,flags:u8,name:String}
impl State{
 fn encode(&self)->Vec<u8>{let mut b=self.id.to_be_bytes().to_vec();b.extend(self.hp.to_be_bytes());b.extend(self.max.to_be_bytes());b.extend([self.radius,self.flags]);b.extend(self.name.as_bytes());b}
 fn decode(b:&[u8])->Option<Self>{if !(14..=214).contains(&b.len()){return None;}let s=Self{id:u32::from_be_bytes(b[..4].try_into().ok()?),hp:f32::from_be_bytes(b[4..8].try_into().ok()?),max:f32::from_be_bytes(b[8..12].try_into().ok()?),radius:b[12],flags:b[13],name:std::str::from_utf8(&b[14..]).ok()?.to_owned()};if !s.hp.is_finite()||!s.max.is_finite()||!(20..=40).contains(&s.radius)||s.flags>31||s.name.chars().count()>50{return None;}Some(s)}
 fn owned(&self)->bool{self.flags&1!=0}
}
fn snapshot(h:&mut dyn ServerHost,e:EntityRef,p:PlayerRef)->Option<State>{let tags=e.tags(h)?;let l=h.living(e)?;let r=crate::minion_bridge::radius(&tags);let flags=u8::from(owner(h,e,p))|u8::from(!tags.iter().any(|x|x==NO_BLOCKS))*2|u8::from(e.custom_name_visible(h)==Some(true))*4|u8::from(tags.iter().any(|x|x==SHOULDER))*8|u8::from(r>20)*16;Some(State{id:e.id(),hp:l.health(h)?,max:l.max_health(h)?,radius:r,flags,name:e.custom_name(h).ok().flatten().map(|n|n.plain()).unwrap_or_default().chars().take(50).collect()})}
pub fn interact(h:&mut dyn ServerHost,e:EntityRef,p:PlayerRef)->bool{
 let Some(tags)=e.tags(h)else{return false;};if !tags.iter().any(|s|s==crate::minion_bridge::TAMED){if p.is_creative(h)==Some(true)&&!tags.iter().any(|s|s.starts_with(crate::minion_bridge::OWNER)){
 e.add_tag(h,crate::minion_bridge::TAMED);e.add_tag(h,&format!("{}{:032x}",crate::minion_bridge::OWNER,p.uuid()));if let Some(m)=h.mob(e){let _=m.set_persistence_required(h);let _=m.set_target(h,None);}return true;}return false;}
 if let Some(s)=snapshot(h,e,p){let _=p.send_payload(h,&PayloadId(OPEN.into()),PayloadBytes(s.encode()));return true;}false
}
struct Open;impl IPayloadHandler for Open{fn handle(&self,b:PayloadBytes,c:&mut dyn IPayloadContext)->Result<(),PayloadHandleError>{let Some(s)=State::decode(&b.0)else{return Err(PayloadHandleError::Failed("invalid tracker state".into()));};let Ok(h)=c.client_host()else{return Ok(());};if h.mod_screen_open(MOD){*ui().lock().unwrap()=Some(Ui::new(s,h));}Ok(())}}
struct Change;impl IPayloadHandler for Change{fn handle(&self,b:PayloadBytes,c:&mut dyn IPayloadContext)->Result<(),PayloadHandleError>{if !(5..=205).contains(&b.0.len()){return Err(PayloadHandleError::Failed("invalid tracker request".into()));}let id=u32::from_be_bytes(b.0[..4].try_into().unwrap());let Ok(p)=c.player()else{return Ok(())};let Ok(h)=c.server_host()else{return Ok(())};let Some(e)=h.entity(id)else{return Ok(())};if e.kind(h).map(|k|k.id(h)).as_deref()!=Some(KIND)||!held(h,p)||!nearby(h,e,p)||!owner(h,e,p){return Ok(());}
 match b.0[4]{0..=2 if b.0.len()==6&&b.0[5]<=1=>{let v=b.0[5]!=0;match b.0[4]{0=>tag(h,e,NO_BLOCKS,!v),1=>{let _=e.set_custom_name_visible(h,v);},2=>tag(h,e,SHOULDER,v),_=>()}},3=>{let Ok(n)=std::str::from_utf8(&b.0[5..])else{return Ok(())};if n.chars().count()<=50&&!n.chars().any(char::is_control){let _=e.set_custom_name(h,if n.is_empty(){None}else{Some(Text::literal(n))});}},_=>{}}
 Ok(())}}
pub fn register(r:&mut dyn Registrar){r.payload_handlers().registrar("1").optional().play_to_client(PayloadId(OPEN.into()),Some(Arc::new(Open)));r.payload_handlers().registrar("1").optional().play_to_server(PayloadId(CHANGE.into()),Arc::new(Change));}
struct TrackerText{title:String,labels:[String;3],continuous:String,once:String}
impl TrackerText{
 fn localized(h:&dyn ClientHost)->Self{
  let text=|key:&str,fallback:&str|h.translate(key).unwrap_or_else(||fallback.into());
  Self{title:text("gui.mutantmonsters.tracker.title","Creeper Minion"),labels:[text("gui.mutantmonsters.tracker.health","Health"),text("gui.mutantmonsters.tracker.explosion","Explosion"),text("gui.mutantmonsters.tracker.radius","Blast radius")],continuous:text("gui.mutantmonsters.tracker.continuous","Continuous"),once:text("gui.mutantmonsters.tracker.once","One time")}
 }
}
struct Ui{s:State,w:Widgets,name:WidgetId,buttons:[WidgetId;3],text:TrackerText}
fn ui()->&'static Mutex<Option<Ui>>{static UI:OnceLock<Mutex<Option<Ui>>>=OnceLock::new();UI.get_or_init(Default::default)}
fn label(i:usize,v:bool)->Text{Text::translate_with_fallback(format!("gui.mutantmonsters.tracker.option.{i}.{}",v as u8),format!("{}: {}",["Destroy blocks","Show name","Ride on shoulder"][i],if v{"ON"}else{"OFF"}),vec![])}
impl Ui{fn new(s:State,h:&dyn ClientHost)->Self{let text=TrackerText::localized(h);let mut w=Widgets::new();let mut f=TextField::new([0.,0.,166.,20.],50);f.set_value(&s.name);f.suggestion=Some(text.title.clone());f.message=h.translate("gui.mutantmonsters.tracker.name").unwrap_or_else(||"Name".into());f.active=s.owned();let name=w.add_text_field(f);let buttons=std::array::from_fn(|i|{let mut b=Button::new([0.,0.,160.,20.],label(i,s.flags&(2<<i)!=0));b.active=s.owned();w.add_button(b)});Self{s,w,name,buttons,text}}
 fn outcome(&mut self,h:&dyn ClientHost,o:Outcome)->Flow{if !self.s.owned(){return Flow::Continue;}let mut p=self.s.id.to_be_bytes().to_vec();match o{Outcome::Pressed(id)=>{if let Some(i)=self.buttons.iter().position(|x|*x==id){self.s.flags^=2<<i;let v=self.s.flags&(2<<i)!=0;if let Some(b)=self.w.button_mut(id){b.label=label(i,v);}p.extend([i as u8,v as u8]);}else{return Flow::Cancel;}},Outcome::Changed(id)|Outcome::Submitted(id) if id==self.name=>{p.push(3);p.extend(self.w.text_field(id).map(|x|x.value()).unwrap_or("").as_bytes());},_=>return if o.handled(){Flow::Cancel}else{Flow::Continue}}
 let _=h.queue_payload_to_server(&PayloadId(CHANGE.into()),PayloadBytes(p));Flow::Cancel}
}
fn own_screen(h:&dyn ClientHost)->bool{h.mod_screen()==Some(MOD)}
pub fn client_tick(h:&mut dyn ClientHost){if !own_screen(h){*ui().lock().unwrap()=None;return;}let alive={let mut state=ui().lock().unwrap();state.as_mut().is_some_and(|u|h.entity(u.s.id).is_some_and(|e|{if let Some(l)=h.living(e){u.s.hp=l.health(h).unwrap_or(u.s.hp);u.s.max=l.max_health(h).unwrap_or(u.s.max);}e.is_alive(h)!=Some(false)}))};if !alive{h.mod_screen_close(MOD);*ui().lock().unwrap()=None;}}
pub fn render(h:&dyn ClientHost,e:&mut ScreenRenderPostEvent){if !own_screen(h){return;}let mut u=ui().lock().unwrap();let Some(u)=u.as_mut()else{return;};let [w,hh]=e.draw.size();let x=(w-176.)/2.;let y=(hh-166.)/2.;if !e.draw.sprite("mutantmonsters:creeper_minion_tracker",[0.,0.,176.,166.],[x,y,176.,166.],None){e.draw.fill([x,y,176.,166.],0xffc6c6c6);}
 e.draw.text(&u.text.title,[x+45.,y+6.],0xff404040,false);let values=[format!("{:.1}/{:.1}",u.s.hp,u.s.max),if u.s.flags&16!=0{u.text.continuous.clone()}else{u.text.once.clone()},format!("{:.1}",f32::from(u.s.radius)/10.)];for (i,(k,v)) in u.text.labels.iter().zip(values).enumerate(){let yy=y+31.+20.*i as f32;e.draw.text(k,[x+13.,yy],0xff404040,false);e.draw.text(&v,[x+110.,yy],0xff404040,false);}
 if let Some(f)=u.w.text_field_mut(u.name){f.rect=[x+5.,y-24.,166.,20.];}for(i,id)in u.buttons.into_iter().enumerate(){if let Some(b)=u.w.button_mut(id){b.rect=[x+8.,y+91.+24.*i as f32,160.,20.];}}let _=u.w.draw(e.draw,h,e.screen.mouse);}
fn handle(h:&dyn ClientHost,f:impl FnOnce(&mut Widgets)->Outcome)->Flow{if !own_screen(h){return Flow::Continue;}let mut u=ui().lock().unwrap();let Some(u)=u.as_mut()else{return Flow::Continue;};let o=f(&mut u.w);u.outcome(h,o)}
pub fn mouse(h:&dyn ClientHost,e:&ScreenMouseButtonPressedPreEvent)->Flow{handle(h,|w|w.mouse_pressed(h,e.screen.mouse,e.button,e.modifiers))}
pub fn release(h:&dyn ClientHost,e:&ScreenMouseButtonReleasedPreEvent)->Flow{handle(h,|w|w.mouse_released(e.button))}
pub fn drag(h:&dyn ClientHost,e:&ScreenMouseDraggedPreEvent)->Flow{handle(h,|w|w.mouse_dragged(h,e.screen.mouse,e.button))}
pub fn key(h:&dyn ClientHost,e:&ScreenKeyPressedPreEvent)->Flow{handle(h,|w|w.key_pressed(h,e.key,e.modifiers))}
pub fn typed(h:&dyn ClientHost,e:&ScreenCharTypedPreEvent)->Flow{handle(h,|w|w.char_typed(h,e.c))}
pub fn action(h:&dyn ClientHost,e:&ScreenActionPreEvent)->Flow{if !matches!(e.input.source,ScreenActionSource::Controller){return Flow::Continue;}match e.input.action{ScreenAction::Navigate(ScreenDirection::Up)=>handle(h,|w|w.key_pressed(h,"key.keyboard.tab",1)),ScreenAction::Navigate(ScreenDirection::Down)=>handle(h,|w|w.key_pressed(h,"key.keyboard.tab",0)),ScreenAction::Activate=>handle(h,|w|w.key_pressed(h,"key.keyboard.enter",0)),_=>Flow::Continue}}
#[cfg(test)]mod tests{use super::*;#[test]fn bounded_state(){let s=State{id:7,hp:3.,max:4.,radius:22,flags:19,name:"Creeper".into()};let q=State::decode(&s.encode()).unwrap();assert_eq!(q.id,7);assert_eq!(q.radius,22);assert!(q.owned());assert!(State::decode(&[0;13]).is_none());}}
