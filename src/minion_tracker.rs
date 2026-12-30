//! Creeper Minion Tracker: server owns the options; native widgets are scoped to this screen.
use mod_api::*;use mod_api::client::widgets::{Button,Outcome,TextField,WidgetId,Widgets};
use std::sync::{Arc,Mutex,OnceLock};
use std::sync::atomic::{AtomicU32,Ordering};
pub const ITEM:&str="mutantmonsters:creeper_minion_tracker";
const MOD:&str="mutantmonsters";const OPEN:&str="mutantmonsters:tracker_open";const CHANGE:&str="mutantmonsters:tracker_change_v2";const ACK:&str="mutantmonsters:tracker_ack_v2";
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
/// Only the requested operation is transmitted; an ACK always contains the
/// server's current snapshot, even for a refused/invalid mutation. Inaccessible
/// entities instead receive a close response (no unrelated entity data leaked).
#[derive(Clone,Debug,PartialEq,Eq)]enum Action{Toggle(u8,bool),Name(String),Refresh}
#[derive(Clone,Debug)]struct Request{id:u32,seq:u32,action:Option<Action>}
fn valid_name(name:&str)->bool{name.chars().count()<=50&&!name.chars().any(char::is_control)}
impl Request{
 fn encode(id:u32,seq:u32,action:&Action)->Vec<u8>{let mut b=id.to_be_bytes().to_vec();b.extend(seq.to_be_bytes());match action{Action::Toggle(i,v)=>b.extend([*i,u8::from(*v)]),Action::Name(n)=>{b.push(3);b.extend(n.as_bytes());},Action::Refresh=>b.push(4)}b}
 fn decode(b:&[u8])->Option<Self>{if !(9..=209).contains(&b.len()){return None;}
  let id=u32::from_be_bytes(b[..4].try_into().ok()?);let seq=u32::from_be_bytes(b[4..8].try_into().ok()?);
  let action=match b[8]{0..=2 if b.len()==10&&b[9]<=1=>Some(Action::Toggle(b[8],b[9]!=0)),3=>std::str::from_utf8(&b[9..]).ok().filter(|n|valid_name(n)).map(|n|Action::Name(n.to_owned())),4 if b.len()==9=>Some(Action::Refresh),_=>None};Some(Self{id,seq,action})}
}
#[derive(Clone,Debug)]struct Reply{id:u32,seq:u32,state:Option<State>}
impl Reply{
 fn encode(&self)->Vec<u8>{let mut b=self.id.to_be_bytes().to_vec();b.extend(self.seq.to_be_bytes());match &self.state{Some(s)=>{b.push(1);b.extend(s.encode());},None=>b.push(0)}b}
 fn decode(b:&[u8])->Option<Self>{if !(9..=223).contains(&b.len()){return None;}let id=u32::from_be_bytes(b[..4].try_into().ok()?);let seq=u32::from_be_bytes(b[4..8].try_into().ok()?);let state=match b[8]{0 if b.len()==9=>None,1=>{let s=State::decode(&b[9..])?;if s.id!=id{return None;}Some(s)},_=>return None};Some(Self{id,seq,state})}
}
struct Change;impl IPayloadHandler for Change{fn handle(&self,b:PayloadBytes,c:&mut dyn IPayloadContext)->Result<(),PayloadHandleError>{
 let Some(request)=Request::decode(&b.0)else{return Err(PayloadHandleError::Failed("invalid tracker request".into()));};let Ok(p)=c.player()else{return Ok(())};let Ok(h)=c.server_host()else{return Ok(())};
 let state=if let Some(e)=h.entity(request.id).filter(|e|e.kind(h).map(|k|k.id(h)).as_deref()==Some(KIND)&&held(h,p)&&nearby(h,*e,p)&&e.tags(h).is_some_and(|t|t.iter().any(|s|s==crate::minion_bridge::TAMED))){
  if owner(h,e,p){match request.action{Some(Action::Toggle(0,v))=>tag(h,e,NO_BLOCKS,!v),Some(Action::Toggle(1,v))=>{let _=e.set_custom_name_visible(h,v);},Some(Action::Toggle(2,v))=>tag(h,e,SHOULDER,v),Some(Action::Name(n))=>{let _=e.set_custom_name(h,if n.is_empty(){None}else{Some(Text::literal(&n))});},_=>{}}}
  snapshot(h,e,p)
 }else{None};
 let _=p.send_payload(h,&PayloadId(ACK.into()),PayloadBytes(Reply{id:request.id,seq:request.seq,state}.encode()));Ok(())
}}
struct Acknowledge;impl IPayloadHandler for Acknowledge{fn handle(&self,b:PayloadBytes,c:&mut dyn IPayloadContext)->Result<(),PayloadHandleError>{
 let Some(reply)=Reply::decode(&b.0)else{return Err(PayloadHandleError::Failed("invalid tracker acknowledgement".into()));};let Ok(h)=c.client_host()else{return Ok(())};
 if own_screen(h){if let Some(u)=ui().lock().unwrap().as_mut(){u.acknowledge(reply);}}Ok(())
}}
pub fn register(r:&mut dyn Registrar){
 r.payload_handlers().registrar("1").optional().play_to_client(PayloadId(OPEN.into()),Some(Arc::new(Open)));
 r.payload_handlers().registrar("1").optional().play_to_server(PayloadId(CHANGE.into()),Arc::new(Change));
 r.payload_handlers().registrar("1").optional().play_to_client(PayloadId(ACK.into()),Some(Arc::new(Acknowledge)));
}
// Monotonic for this guest instance, not reset when reopening a screen. A delayed
// ACK for a previous screen or an earlier name edit can never overwrite the latest
// pending request. Counter wrap is harmless except beyond billions of requests.
fn next_seq()->u32{static SEQ:AtomicU32=AtomicU32::new(1);SEQ.fetch_add(1,Ordering::Relaxed)}
#[derive(Clone,Debug)]struct Pending{seq:u32,ticks:u16,action:Action}
impl Pending{fn matches(&self,id:u32,reply:&Reply)->bool{id==reply.id&&self.seq==reply.seq}}
// No per-world tick polling: only an open supported tracker refreshes every 40
// client ticks. Pending writes time out closed; no optimistic retries.
const REFRESH_TICKS:u16=40;const ACK_TIMEOUT:u16=100;
struct TrackerText{title:String,labels:[String;3],continuous:String,once:String}
impl TrackerText{
 fn localized(h:&dyn ClientHost)->Self{
  let text=|key:&str,fallback:&str|h.translate(key).unwrap_or_else(||fallback.into());
  Self{title:text("gui.mutantmonsters.tracker.title","Creeper Minion"),labels:[text("gui.mutantmonsters.tracker.health","Health"),text("gui.mutantmonsters.tracker.explosion","Explosion"),text("gui.mutantmonsters.tracker.radius","Blast radius")],continuous:text("gui.mutantmonsters.tracker.continuous","Continuous"),once:text("gui.mutantmonsters.tracker.once","One time")}
 }
}
struct Ui{s:State,w:Widgets,name:WidgetId,buttons:[WidgetId;3],text:TrackerText,supported:bool,pending:Option<Pending>,refresh_ticks:u16,close:bool}
fn ui()->&'static Mutex<Option<Ui>>{static UI:OnceLock<Mutex<Option<Ui>>>=OnceLock::new();UI.get_or_init(Default::default)}
fn label(i:usize,v:bool)->Text{Text::translate_with_fallback(format!("gui.mutantmonsters.tracker.option.{i}.{}",v as u8),format!("{}: {}",["Destroy blocks","Show name","Ride on shoulder"][i],if v{"ON"}else{"OFF"}),vec![])}
impl Ui{
 fn new(s:State,h:&dyn ClientHost)->Self{Self::from_text(s,h.has_channel(&PayloadId(CHANGE.into())),TrackerText::localized(h),h.translate("gui.mutantmonsters.tracker.name").unwrap_or_else(||"Name".into()))}
 fn from_text(s:State,supported:bool,text:TrackerText,name_label:String)->Self{let mut w=Widgets::new();let mut f=TextField::new([0.,0.,166.,20.],50);f.set_value(&s.name);f.suggestion=Some(text.title.clone());f.message=name_label;f.active=s.owned()&&supported;let name=w.add_text_field(f);let buttons=std::array::from_fn(|i|{let mut b=Button::new([0.,0.,160.,20.],label(i,s.flags&(2<<i)!=0));b.active=s.owned()&&supported;w.add_button(b)});Self{s,w,name,buttons,text,supported,pending:None,refresh_ticks:0,close:false}}
 fn mutation_pending(&self)->bool{self.pending.as_ref().is_some_and(|p|!matches!(p.action,Action::Refresh))}
 fn set_widgets(&mut self){let editable=self.s.owned()&&self.supported&&!self.close;let mutation_pending=self.mutation_pending();
  for(i,id)in self.buttons.into_iter().enumerate(){if let Some(b)=self.w.button_mut(id){b.label=label(i,self.s.flags&(2<<i)!=0);b.active=editable&&!mutation_pending;}}
  if let Some(f)=self.w.text_field_mut(self.name){f.active=editable;if self.pending.is_none()&&f.value()!=self.s.name{f.set_value(&self.s.name);}}
 }
 fn send(&mut self,h:&dyn ClientHost,action:Action){if !self.supported||self.close{return;}let seq=next_seq();
  if h.queue_payload_to_server(&PayloadId(CHANGE.into()),PayloadBytes(Request::encode(self.s.id,seq,&action))).is_ok(){self.pending=Some(Pending{seq,ticks:0,action});self.refresh_ticks=0;}else{self.pending=None;self.close=true;}self.set_widgets();
 }
 fn acknowledge(&mut self,reply:Reply){if !self.pending.as_ref().is_some_and(|p|p.matches(self.s.id,&reply)){return;}self.pending=None;self.refresh_ticks=0;
  if let Some(s)=reply.state{self.s=s;}else{self.close=true;}self.set_widgets();
 }
 fn tick(&mut self,h:&dyn ClientHost){if self.close||!self.supported{return;}if let Some(p)=self.pending.as_mut(){p.ticks=p.ticks.saturating_add(1);if p.ticks>=ACK_TIMEOUT{self.close=true;}return;}
  self.refresh_ticks=self.refresh_ticks.saturating_add(1);if self.refresh_ticks>=REFRESH_TICKS{self.send(h,Action::Refresh);}
 }
 fn outcome(&mut self,h:&dyn ClientHost,o:Outcome)->Flow{if !self.s.owned()||!self.supported||self.close{return if o.handled(){Flow::Cancel}else{Flow::Continue};}
  match o{Outcome::Pressed(id)=>{if !self.mutation_pending(){if let Some(i)=self.buttons.iter().position(|x|*x==id){self.send(h,Action::Toggle(i as u8,self.s.flags&(2<<i)==0));}}},
   Outcome::Changed(id)|Outcome::Submitted(id) if id==self.name=>{let n=self.w.text_field(id).map(|x|x.value()).unwrap_or("").to_owned();if !valid_name(&n){let last=match self.pending.as_ref().map(|p|&p.action){Some(Action::Name(v))=>v.clone(),_=>self.s.name.clone()};if let Some(f)=self.w.text_field_mut(self.name){f.set_value(&last);}return Flow::Cancel;}
    // Latest edit takes precedence. TCP preserves order; only its exact ACK
    // can update the widgets. Earlier ACKs cannot erase an unfinished name.
    let duplicate=match self.pending.as_ref().map(|p|&p.action){Some(Action::Name(v))=>v==&n,_=>n==self.s.name};if !duplicate{self.send(h,Action::Name(n));}},
   _=>return if o.handled(){Flow::Cancel}else{Flow::Continue}}
  Flow::Cancel
 }
}
fn own_screen(h:&dyn ClientHost)->bool{h.mod_screen()==Some(MOD)}
pub fn clear(){*ui().lock().unwrap()=None;}
pub fn client_tick(h:&mut dyn ClientHost){if !own_screen(h){clear();return;}
 let alive={let mut state=ui().lock().unwrap();state.as_mut().is_some_and(|u|{if u.close{return false;}
  if !h.entity(u.s.id).is_some_and(|e|{if let Some(l)=h.living(e){u.s.hp=l.health(h).unwrap_or(u.s.hp);u.s.max=l.max_health(h).unwrap_or(u.s.max);}e.is_alive(h)!=Some(false)}){return false;}
  u.tick(h);!u.close})};if !alive{h.mod_screen_close(MOD);clear();}}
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
#[cfg(test)]mod tests{use super::*;
 fn state()->State{State{id:7,hp:3.,max:4.,radius:22,flags:19,name:"Creeper".into()}}
 fn test_ui()->Ui{Ui::from_text(state(),true,TrackerText{title:"Creeper".into(),labels:std::array::from_fn(|_|String::new()),continuous:"Continuous".into(),once:"Once".into()},"Name".into())}
 #[test]fn refused_option_restores_confirmed_widgets(){let mut u=test_ui();u.pending=Some(Pending{seq:2,ticks:0,action:Action::Toggle(0,false)});u.set_widgets();assert_eq!(u.s.flags,19);assert!(!u.w.button(u.buttons[0]).unwrap().active);u.acknowledge(Reply{id:7,seq:2,state:Some(state())});assert_eq!(u.s.flags,19);assert!(u.w.button(u.buttons[0]).unwrap().active);}
 #[test]fn latest_name_and_ownership_are_authoritative(){let mut u=test_ui();u.pending=Some(Pending{seq:2,ticks:0,action:Action::Name("New".into())});u.w.text_field_mut(u.name).unwrap().set_value("New");u.acknowledge(Reply{id:7,seq:1,state:Some(state())});assert_eq!(u.w.text_field(u.name).unwrap().value(),"New");let mut denied=state();denied.flags&=!1;u.acknowledge(Reply{id:7,seq:2,state:Some(denied)});assert_eq!(u.w.text_field(u.name).unwrap().value(),"Creeper");assert!(!u.w.text_field(u.name).unwrap().active);assert!(!u.w.button(u.buttons[0]).unwrap().active);}
 #[test]fn accepted_toggle_and_close_reply_are_applied(){let mut u=test_ui();u.pending=Some(Pending{seq:3,ticks:0,action:Action::Toggle(0,false)});let mut applied=state();applied.flags&=!2;u.acknowledge(Reply{id:7,seq:3,state:Some(applied)});assert_eq!(u.s.flags,17);u.pending=Some(Pending{seq:4,ticks:0,action:Action::Refresh});u.acknowledge(Reply{id:7,seq:4,state:None});assert!(u.close);assert!(!u.w.button(u.buttons[0]).unwrap().active);}
 #[test]fn refresh_does_not_interrupt_controls(){let mut u=test_ui();u.pending=Some(Pending{seq:3,ticks:0,action:Action::Refresh});u.set_widgets();assert!(u.w.button(u.buttons[0]).unwrap().active);assert!(u.w.text_field(u.name).unwrap().active);}

 #[test]fn bounded_state(){let q=State::decode(&state().encode()).unwrap();assert_eq!(q.id,7);assert_eq!(q.radius,22);assert!(q.owned());assert!(State::decode(&[0;13]).is_none());}
 #[test]fn request_wire_roundtrip(){for action in [Action::Toggle(0,false),Action::Toggle(2,true),Action::Name("".into()),Action::Name("🧪".repeat(50)),Action::Refresh]{let r=Request::decode(&Request::encode(7,11,&action)).unwrap();assert_eq!((r.id,r.seq),(7,11));assert_eq!(r.action,Some(action));}}
 #[test]fn malformed_mutations_have_no_action_but_keep_correlation(){for bad in [Action::Toggle(3,false),Action::Toggle(9,true),Action::Name("bad\nname".into()),Action::Name("a".repeat(51))]{let r=Request::decode(&Request::encode(7,12,&bad)).unwrap();assert_eq!((r.id,r.seq),(7,12));assert!(r.action.is_none());}let mut bytes=Request::encode(7,12,&Action::Toggle(1,true));bytes[9]=2;assert!(Request::decode(&bytes).unwrap().action.is_none());assert!(Request::decode(&[0;8]).is_none());assert!(Request::decode(&[0;210]).is_none());}
 #[test]fn reply_wire_roundtrip_and_reject_mismatched_entity(){let r=Reply{ id:7,seq:13,state:Some(state())};let q=Reply::decode(&r.encode()).unwrap();assert_eq!((q.id,q.seq),(7,13));assert_eq!(q.state.unwrap().flags,19);let closed=Reply{id:7,seq:13,state:None};assert!(Reply::decode(&closed.encode()).unwrap().state.is_none());let mut wrong=r.encode();wrong[3]=8;assert!(Reply::decode(&wrong).is_none());let mut tail=closed.encode();tail.push(0);assert!(Reply::decode(&tail).is_none());}
 #[test]fn stale_ack_never_matches_pending(){let pending=Pending{seq:14,ticks:0,action:Action::Name("New".into())};assert!(!pending.matches(7,&Reply{id:7,seq:13,state:Some(state())}));assert!(!pending.matches(7,&Reply{id:8,seq:14,state:None}));assert!(pending.matches(7,&Reply{id:7,seq:14,state:Some(state())}));assert!(pending.matches(7,&Reply{id:7,seq:14,state:None}));}
}
