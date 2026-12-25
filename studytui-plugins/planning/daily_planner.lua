study.command("Daily planner: top 3", function()
  local t = {}
  for _, k in ipairs({"tasks", "assignments", "projects"}) do
    for _, v in ipairs(study.data[k]) do if v.done ~= "1" then t[#t+1] = v end end
  end
  local function key(v) return (v.due and v.due ~= "") and v.due or "9999" end
  table.sort(t, function(a, b) return key(a) < key(b) end)
  local out = {}; for i = 1, math.min(3, #t) do out[i] = i .. ". " .. t[i].title .. "  " .. (t[i].due or "") end
  study.show("Today, do these first", out)
end)
