study.home(function()
  local best
  for _, e in ipairs(study.data.exams) do
    if (e.due or "") >= os.date("%Y-%m-%d") and (not best or e.due < best.due) then best = e end
  end
  if not best then return "" end
  local y, m, d = best.due:match("(%d+)-(%d+)-(%d+)")
  local days = math.ceil((os.time{year=y, month=m, day=d, hour=0} - os.time()) / 86400)
  return ">>> " .. best.title .. ": " .. math.max(days, 0) .. " day(s) left <<<"
end)
