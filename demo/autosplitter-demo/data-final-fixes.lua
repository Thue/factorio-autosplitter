-- Automation: one science pack, a few seconds
local t = data.raw.technology.automation
t.unit = {count = 1, time = 5, ingredients = {{"automation-science-pack", 1}}}
-- The silo must not take the power from the lab
data.raw["rocket-silo"]["rocket-silo"].active_energy_usage = "100kW"
