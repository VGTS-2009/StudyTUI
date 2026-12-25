study.command("Syllabus: add chapter", function()
  study.ask("Subject: chapter", function(v) if v:match("^.-:.+") then study.append("syllabus", "0\t" .. v) end end)
end)
study.command("Syllabus: tick / progress", function()
  local t, menu, sum = study.lines("syllabus"), {}, {}
  for i, l in ipairs(t) do
    local d, s, c = l:match("^(%d)\t(.-):%s*(.*)$")
    if d then
      menu[#menu+1] = i .. (d == "1" and ".[x] " or ".[ ] ") .. c
      sum[s] = sum[s] or {0, 0}; sum[s][1] = sum[s][1] + tonumber(d); sum[s][2] = sum[s][2] + 1
    end
  end
  local pct = {}; for s, c in pairs(sum) do pct[#pct+1] = s .. " " .. math.floor(100 * c[1] / c[2]) .. "%" end
  study.ask(table.concat(pct, ", ") .. " | toggle no.: " .. table.concat(menu, " "), function(v)
    local i = math.tointeger(tonumber(v))
    if i and t[i] then t[i] = (t[i]:sub(1, 1) == "1" and "0" or "1") .. t[i]:sub(2); study.write("syllabus", t) end
  end)
end)
