study.command("Weekly report", function()
  local since, mins = os.date("%Y-%m-%d", os.time() - 6 * 86400), 0
  local f = io.open(study.dir .. "/focus.txt")
  if f then
    for l in f:lines() do local d, m = l:match("^(%S+) (%d+)$"); if d and d >= since then mins = mins + tonumber(m) end end
    f:close()
  end
  local by = {}
  for _, t in ipairs(study.data.tasks) do
    local s = (t.subject and t.subject ~= "") and t.subject or "No subject"
    by[s] = by[s] or {0, 0}; by[s][2] = by[s][2] + 1
    if t.done == "1" then by[s][1] = by[s][1] + 1 end
  end
  local out = {}
  for s, c in pairs(by) do out[#out+1] = s .. ": " .. c[1] .. "/" .. c[2] .. " tasks done" end
  table.sort(out); table.insert(out, 1, "Focus, last 7 days: " .. mins .. " min")
  study.show("Weekly report", out)
end)
