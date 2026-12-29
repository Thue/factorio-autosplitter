-- The end of the game comes from Space Age itself (core/lualib/space-finish-script.lua), when the platform arrives. This only makes a platform that is almost there.
commands.add_command("fly", "A space platform flies the last kilometres to the solar system edge.", function(command)
  local player = game.get_player(command.player_index)
  local force = player.force
  force.unlock_space_platforms()
  for _, l in pairs{"aquilo", "solar-system-edge"} do force.unlock_space_location(l) end
  local platform = force.create_space_platform{name = "Almost there", planet = "nauvis", starter_pack = "space-platform-starter-pack"}
  platform.apply_starter_pack()
  local schedule = platform.get_schedule()
  schedule.add_record{station = "solar-system-edge"}
  platform.space_connection = "aquilo-solar-system-edge"
  platform.distance = 0.998
  platform.paused = false
  storage.platform = platform
  player.print("The platform is on its way to the solar system edge.")
end)

-- It has no engines, so it is pushed
script.on_event(defines.events.on_tick, function()
  local p = storage.platform
  if not p then return end
  if not p.valid or p.space_location then storage.platform = nil return end
  p.speed = 1
end)
