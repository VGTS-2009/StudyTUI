study.command("Past paper: add", function()
  study.ask("subject score max minutes  e.g. Physics 62 80 150", function(v)
    if v:match("^.-%s+%d+%s+%d+%s+%d+$") then study.append("papers", os.date("%Y-%m-%d") .. " " .. v) else study.notify("Wrong format") end
  end)
end)
study.command("Past paper: progress", function()
  local out = {}
  for _, l in ipairs(study.lines("papers")) do
    local d, s, a, b, m = l:match("^(%S+) (.-)%s+(%d+)%s+(%d+)%s+(%d+)$")
    if d and tonumber(b) > 0 then out[#out+1] = string.format("%s  %s  %.0f%%  %s min", s, d, 100 * a / b, m) end
  end
  table.sort(out); study.show("Past papers", out)
end)
