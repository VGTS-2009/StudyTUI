local function path() return study.dir .. "/files/timetable.txt" end
local function read()
  local t, f = {}, io.open(path())
  if f then for l in f:lines() do t[#t+1] = l end; f:close() end
  return t
end
local function write(t)
  local f = assert(io.open(path(), "w")); for _, l in ipairs(t) do f:write(l .. "\n") end; f:close()
end
study.command("Timetable: add class", function()
  study.ask("e.g. Mon 09:00 Physics", function(v)
    if not v:match("^%a%a%a %d%d:%d%d .+") then return study.notify("Format: Mon 09:00 Physics") end
    local t = read(); t[#t+1] = v; write(t); study.notify("Class added")
  end)
end)
study.command("Timetable: show week", function() study.show("Timetable", read()) end)
study.command("Timetable: remove class", function()
  local t, menu = read(), {}
  for i, l in ipairs(t) do menu[i] = i .. ". " .. l end
  study.ask("Number: " .. table.concat(menu, "  "), function(v)
    local i = math.tointeger(tonumber(v))
    if i and t[i] then table.remove(t, i); write(t) end
  end)
end)
study.home(function()
  local day, today = os.date("%a"):lower(), {}
  for _, l in ipairs(read()) do if l:sub(1, 3):lower() == day then today[#today+1] = l:sub(5) end end
  table.sort(today)
  return #today > 0 and ("Today: " .. table.concat(today, " | ")) or ""
end)
