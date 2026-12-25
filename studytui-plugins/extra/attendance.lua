local MIN = 75
local function path() return study.dir .. "/files/attendance.txt" end
local function totals()
  local t, f = {}, io.open(path())
  if f then
    for l in f:lines() do
      local s, m = l:match("^(.-)\t([pa])$")
      if s then t[s] = t[s] or {0, 0}; t[s][2] = t[s][2] + 1; if m == "p" then t[s][1] = t[s][1] + 1 end end
    end
    f:close()
  end
  return t
end
study.command("Attendance: mark", function()
  study.ask("Subject then p or a (e.g. Physics p)", function(v)
    local s, m = v:match("^%s*(.-)%s+([pPaA])%s*$")
    if not s then return study.notify("Format: Subject p") end
    local f = assert(io.open(path(), "a")); f:write(s .. "\t" .. m:lower() .. "\n"); f:close()
    study.notify("Marked " .. s)
  end)
end)
study.command("Attendance: summary", function()
  local out = {}
  for s, c in pairs(totals()) do out[#out+1] = string.format("%s  %d/%d  %.0f%%", s, c[1], c[2], 100 * c[1] / c[2]) end
  table.sort(out); study.show("Attendance", out)
end)
study.home(function()
  local low = {}
  for s, c in pairs(totals()) do if 100 * c[1] / c[2] < MIN then low[#low+1] = s end end
  return #low > 0 and ("Low attendance: " .. table.concat(low, ", ")) or ""
end)
