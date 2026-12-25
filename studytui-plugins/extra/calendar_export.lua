study.command("Calendar: export .ics", function()
  local out, n = {"BEGIN:VCALENDAR", "VERSION:2.0", "PRODID:-//studytui//EN"}, 0
  for _, kind in ipairs({"exams", "tasks", "assignments", "projects"}) do
    for _, v in ipairs(study.data[kind]) do
      local y, m, d = (v.due or ""):match("^(%d+)-(%d+)-(%d+)$")
      if y and v.done ~= "1" then
        n = n + 1
        local title = (v.title or ""):gsub("([\\;,])", "\\%1")
        for _, l in ipairs({"BEGIN:VEVENT", "UID:" .. (v.id or n) .. "@studytui", "DTSTAMP:" .. os.date("!%Y%m%dT%H%M%SZ"),
          "DTSTART;VALUE=DATE:" .. y .. m .. d, "SUMMARY:" .. kind:sub(1, -2) .. ": " .. title, "END:VEVENT"}) do out[#out+1] = l end
      end
    end
  end
  out[#out+1] = "END:VCALENDAR"
  local p = study.dir .. "/calendar.ics"
  local f = assert(io.open(p, "wb")); f:write(table.concat(out, "\r\n") .. "\r\n"); f:close()
  study.notify(n .. " events saved to " .. p)
end)
