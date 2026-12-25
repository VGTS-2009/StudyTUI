local f = {km=1000, m=1, cm=0.01, mi=1609.344, ft=0.3048, ["in"]=0.0254}
local w = {kg=1, g=0.001, lb=0.45359237}
study.command("Units: convert", function()
  study.ask("e.g. 10 km mi", function(v)
    local n, a, b = v:match("^([%d%.%-]+)%s+(%a+)%s+(%a+)$")
    local t = f[a] and f or w
    if tonumber(n) and t[a] and t[b] then study.show("Result", {string.format("%g %s = %g %s", n, a, n * t[a] / t[b], b)})
    else study.notify("Unknown units") end
  end)
end)
study.command("Units: physics constants", function()
  study.show("Constants", {"c = 299792458 m/s", "h = 6.62607015e-34 J s", "e = 1.602176634e-19 C", "k = 1.380649e-23 J/K", "N_A = 6.02214076e23 /mol", "g = 9.80665 m/s^2", "G = 6.6743e-11"})
end)
