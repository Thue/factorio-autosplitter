# The base game, without Space Age: a real rocket launch, and the game itself decides that it is won.
menu(); generator(); click(819, 139); click(760, 709, 'InGame'); skip(); empty_place(); N[0] = len(said())
print('    ', lua('return "space age: "..tostring(script.active_mods["space-age"])'))
print('    ', lua("""local s,a=p.surface,p.position s.create_entity{name="electric-energy-interface",position={a.x+4,a.y-6},force="player"} s.create_entity{name="substation",position={a.x+8,a.y-6},force="player"}
silo=s.create_entity{name="rocket-silo",position={a.x+14,a.y},force="player"} silo.rocket_parts=100 game.speed=3 return "silo" """))
for _ in range(80):
    if lua('return tostring(silo.rocket_silo_status==defines.rocket_silo_status.rocket_ready)') == 'OK true': break
    time.sleep(.3)
print('    ', lua('return "cargo "..silo.get_inventory(defines.inventory.rocket_silo_rocket).insert{name="satellite"}')); expect('the rocket is ready', wait=.3)
print('    ', lua('return "launched "..tostring(silo.launch_rocket())')); expect('rocket launch in the base game', 'SPLIT 0', wait=20); shot('rocket')
