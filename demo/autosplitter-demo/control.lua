-- Builds the place for the demo around the start of a new game. The rest is the normal base game, also the victory.
local X1, X2, Y1, Y2 = -26, 27, -13, 15

local function build(s)
  local force = game.forces.player
  s.request_to_generate_chunks({0, 0}, 3)
  s.force_generate_chunk_requests()
  s.always_day = true
  local area = {{X1 - 2, Y1 - 2}, {X2 + 2, Y2 + 2}}
  for _, e in pairs(s.find_entities_filtered{area = area}) do if e.type ~= "character" then e.destroy() end end
  s.destroy_decoratives{area = area}
  local tiles = {}
  for x = X1, X2 do for y = Y1, Y2 do
    local water = x <= -20 and y >= 9
    tiles[#tiles + 1] = {name = water and "water" or "grass-1", position = {x, y}}
  end end
  s.set_tiles(tiles)

  local function put(name, x, y, more)
    local e = {name = name, position = {x, y}, force = force, create_build_effect_smoke = false}
    for k, v in pairs(more or {}) do e[k] = v end
    return assert(s.create_entity(e), name)
  end
  local function label(text, x, y)
    rendering.draw_text{text = text, surface = s, target = {x, y}, color = {1, 0.85, 0.4}, scale = 1.6, alignment = "center", font = "default-bold"}
  end

  -- power: pump, boiler, two steam engines
  put("offshore-pump", -22.5, 8.5, {direction = defines.direction.south})
  for y = 5.5, 7.5 do put("pipe", -22.5, y) end
  for x = -21.5, -20.5 do put("pipe", x, 5.5) end
  put("boiler", -18.5, 5, {direction = defines.direction.north}).insert{name = "coal", count = 50}
  put("steam-engine", -18.5, 1.5); put("steam-engine", -18.5, -3.5)
  local poles = {{-15.5, -1.5}, {-8.5, -1.5}, {-1.5, -3.5}, {5.5, -3.5}, {12.5, -1.5}}
  for _, p in pairs(poles) do put("medium-electric-pole", p[1], p[2]) end

  -- tech
  put("lab", -8.5, -5.5); label("tech: automation", -8.5, -9.5)

  -- achievement and blueprint: only a place for them
  label("achievement: automate-this", -8.5, 3)
  label("blueprint: Mall", 8.5, -0.8)   -- not at the bottom in the middle: the popups of the achievements are there, and take the clicks

  -- alert: gears in the chest
  local chest = put("steel-chest", 3.5, -5.5)
  local speaker = put("programmable-speaker", 6.5, -5.5)
  local red = defines.wire_connector_id.circuit_red
  chest.get_wire_connector(red, true).connect_to(speaker.get_wire_connector(red, true))
  local gear = {type = "item", name = "iron-gear-wheel"}
  speaker.parameters = {playback_volume = 1, playback_mode = "local", allow_polyphony = false, volume_controlled_by_signal = false}
  speaker.alert_parameters = {show_alert = true, show_on_map = true, icon_signal_id = gear, alert_message = "Gears are ready"}
  speaker.get_or_create_control_behavior().circuit_condition = {comparator = ">", first_signal = gear, constant = 0}
  label("alert: Gears are ready", 5, -9.5)

  -- victory: a rocket that is ready
  storage.silo = put("rocket-silo", 19.5, 4.5)
  storage.silo.rocket_parts = 100
  label("victory", 19.5, 9.7)
end

local function mall(stack)
  stack.set_stack{name = "blueprint"}
  local e = {}
  local function add(name, x, y, more)
    local n = {entity_number = #e + 1, name = name, position = {x, y}}
    for k, v in pairs(more or {}) do n[k] = v end
    e[#e + 1] = n
  end
  for i, recipe in pairs{"transport-belt", "inserter", "electronic-circuit"} do
    local x = i * 3 - 1.5
    add("assembling-machine-1", x, 1.5, {recipe = recipe})
    add("inserter", x, 3.5, {direction = defines.direction.north}); add("wooden-chest", x, 4.5)
    add("inserter", x, -0.5, {direction = defines.direction.north})
  end
  for x = 0.5, 8.5 do add("transport-belt", x, -1.5, {direction = defines.direction.east}) end
  add("small-electric-pole", 3, 3.5); 
  stack.set_blueprint_entities(e)
  stack.label = "Mall"
end

script.on_init(function()
  if game.tick > 0 or not remote.interfaces.freeplay then return end   -- never in a game that exists already
  storage.demo = true
  remote.call("freeplay", "set_skip_intro", true)
  remote.call("freeplay", "set_disable_crashsite", true)
  remote.call("freeplay", "set_created_items", {})
  local force = game.forces.player
  for _, t in pairs{"steam-power", "electronics", "automation-science-pack"} do force.technologies[t].researched = true end
  build(game.surfaces.nauvis)
end)

script.on_event(defines.events.on_player_created, function(event)
  if not storage.demo then return end
  local p = game.get_player(event.player_index)
  mall(p.get_main_inventory()[1])
  for _, i in pairs{{"automation-science-pack", 1}, {"iron-plate", 9}, {"electronic-circuit", 3}, {"iron-gear-wheel", 10}} do p.insert{name = i[1], count = i[2]} end
end)

-- A rocket does not fly empty, so it gets a fish
script.on_nth_tick(20, function()
  local silo = storage.silo
  if not silo then return end
  if not silo.valid then storage.silo = nil return end
  if silo.rocket_silo_status ~= defines.rocket_silo_status.rocket_ready then return end
  local cargo = silo.get_inventory(defines.inventory.rocket_silo_rocket)
  if cargo and (not cargo.is_empty() or cargo.insert{name = "raw-fish", count = 1} > 0) then storage.silo = nil end
end)
