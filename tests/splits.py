# The starts and all splits but the blueprints.
menu(); state = status(); print('ok  ' if state == 'ready, 4 of 5 segments split by themselves' else 'FAIL', 'status', state); generator()
expect('opening the map generator', wait=.5)
click(819, 139); expect('dice', 'START')
click(819, 139); expect('dice again', 'RESET', 'START')
type_seed(7654321); expect('typed seed', wait=.5)
click(819, 139); expect('dice after that', 'RESET', 'START')
click(760, 709, 'InGame'); expect('the map starts, timer runs already', wait=.5)
skip()
def research(n): return lua(f'p.force.technologies["{n}"].researched=true return "{n}"')
research('logistics'); expect('another tech', wait=.5)
research('automation'); expect('tech', 'SPLIT 0')
hand('split'); expect('split by hand', 'SPLIT 1')
print('    ', lua('p.unlock_achievement("as-test-popup") return "unlocked"')); expect('achievement', 'SPLIT 2'); shot('popup')
SPEAKER = """local s=p.surface local a=p.position a.x=a.x+(DX)
for _,e in pairs(s.find_entities_filtered{area={{a.x,a.y+2},{a.x+8,a.y+11}},type={"tree","simple-entity"}}) do e.destroy() end
s.create_entity{name="electric-energy-interface",position={a.x+4,a.y+4},force="player"} s.create_entity{name="medium-electric-pole",position={a.x+4,a.y+7},force="player"}
local k=s.create_entity{name="programmable-speaker",position={a.x+2,a.y+7},force="player"}
k.alert_parameters={show_alert=true,show_on_map=true,alert_message="TEXT",icon_signal_id={type="item",name="iron-plate"}}
local c=s.create_entity{name="constant-combinator",position={a.x+2,a.y+9},force="player"}
c.get_or_create_control_behavior().get_section(1).set_slot(1,{value={type="item",name="iron-plate",quality="normal"},min=5})
k.get_wire_connector(defines.wire_connector_id.circuit_red,true).connect_to(c.get_wire_connector(defines.wire_connector_id.circuit_red,true))
k.get_or_create_control_behavior().circuit_condition={comparator=">",first_signal={type="item",name="iron-plate"},constant=0} return "speaker" """
print('    ', lua(SPEAKER.replace('DX', '0').replace('TEXT', 'Something else'))); expect('another alert', wait=1)
print('    ', lua(SPEAKER.replace('DX', '-14').replace('TEXT', 'Splitme now'))); expect('alert', 'SPLIT 3')
shot('alert')
print('    ', lua('game.set_game_state{game_finished=true,player_won=true,can_continue=true,victorious_force=p.force} return "won"')); expect('victory screen', 'SPLIT 4'); shot('victory')
click(893, 676, 'InGame'); print('    ', lua('game.auto_save("test") return "saved"')); time.sleep(1); until('InGame'); hand('reset'); N[0] = len(said()); quit_map()
generator(334)   # lower, as there is a button "Continue" now
type_seed(7654321); expect('set seed, before the map', wait=.5)
click(760, 709, 'InGame'); expect('set seed: the map starts', 'START'); print('    ', [l.strip() for l in open(W + '/host.txt') if 'new map' in l][-1:])
skip(); print('    ', lua('p.unlock_achievement("as-test-popup") return "unlocked again, in another map"')); time.sleep(.6); shot('popup2')
hand('reset'); N[0] = len(said()); quit_map()
click(640, 281, 'InGame'); expect('a loaded save does not start the timer'); print('     game says', lua('return game.tick'))
print('slowest', [l.strip() for l in open(W + '/host.txt') if 'slowest' in l][-1:])
