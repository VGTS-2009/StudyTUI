local function stamp(s) local y,m,d = s:match("^(%d+)-(%d+)-(%d+)$"); if y then return os.time{year=y, month=m, day=d, hour=12} end end
study.command("Exam planner: split syllabus", function()
  local ex, menu = {}, {}
  for _, e in ipairs(study.data.exams) do
    if stamp(e.due or "") and stamp(e.due) > os.time() then ex[#ex+1] = e; menu[#menu+1] = #ex .. ". " .. e.title .. " (" .. e.due .. ")" end
  end
  if #ex == 0 then return study.notify("Add an exam with a future date first") end
  study.ask("Exam number: " .. table.concat(menu, "  "), function(v)
    local e = ex[tonumber(v)]; if not e then return end
    study.ask("Topics, separated by commas", function(list)
      local topics = {}
      for t in list:gmatch("[^,]+") do if t:match("%S") then topics[#topics+1] = t:match("^%s*(.-)%s*$") end end
      local days = math.max(1, math.floor((stamp(e.due) - os.time()) / 86400))
      for i, t in ipairs(topics) do
        local offset = math.floor((i - 1) * days / #topics)
        study.add("tasks", "Study: " .. t, e.subject or "", os.date("%Y-%m-%d", os.time() + offset * 86400))
      end
      study.notify(#topics .. " tasks planned")
    end)
  end)
end)
