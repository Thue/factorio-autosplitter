-- Runs Lua code that arrives by UDP (lab.py: lua('...')). Unlike /c, this does not switch achievements off. p: the player
script.on_event(defines.events.on_tick, function() helpers.recv_udp() end)
script.on_event(defines.events.on_udp_packet_received, function(e)
  p = game.get_player(1)
  local f, m = load(e.payload); if not f then log("LUA ERROR " .. m) return end
  local ok, m = pcall(f); log(ok and "LUA OK " .. tostring(m) or "LUA ERROR " .. tostring(m))
end)
