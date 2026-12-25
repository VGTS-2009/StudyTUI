local file = function() return study.dir .. "/focus.txt" end
local start
study.command("Focus: start", function() start = os.time(); study.notify("Focus session started") end)
study.command("Focus: stop", function()
  if not start then return study.notify("No session running") end
  local m = math.floor((os.time() - start) / 60); start = nil
  local f = assert(io.open(file(), "a")); f:write(os.date("%Y-%m-%d") .. " " .. m .. "\n"); f:close()
  study.notify("Logged " .. m .. " min")
end)
study.home(function()
  local total, today, f = 0, os.date("%Y-%m-%d"), io.open(file())
  if f then
    for l in f:lines() do
      local d, m = l:match("^(%S+) (%d+)$")
      if d == today then total = total + tonumber(m) end
    end
    f:close()
  end
  return "Focused today: " .. total .. " min"
end)
