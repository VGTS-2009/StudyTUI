study.command("Grades: GPA", function()
  study.ask("credits:grade_points, e.g. 4:9, 3:8", function(v)
    local c, p = 0, 0
    for a, b in v:gmatch("([%d%.]+)%s*:%s*([%d%.]+)") do
      a, b = tonumber(a), tonumber(b)
      if a and b then c = c + a; p = p + a * b end
    end
    if c > 0 then study.show("GPA", {string.format("%.2f over %g credits", p / c, c)}) end
  end)
end)
study.command("Grades: marks needed in final", function()
  study.ask("current% final_weight% target%  e.g. 70 40 80", function(v)
    local cur, w, goal = v:match("([%d%.]+)%s+([%d%.]+)%s+([%d%.]+)")
    cur, w, goal = tonumber(cur), tonumber(w), tonumber(goal)
    if not (cur and w and goal) or w <= 0 or w > 100 then return study.notify("Enter three numbers") end
    local need = (goal - cur * (100 - w) / 100) / (w / 100)
    study.show("Final exam", {string.format("You need %.1f%%", need), need > 100 and "Target is out of reach" or ""})
  end)
end)
