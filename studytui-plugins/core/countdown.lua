study.home(function()
  local n = 0
  for _, v in ipairs(study.data.tasks) do if v.done ~= "1" then n = n + 1 end end
  return "Open tasks: " .. n
end)
study.command("Add revision task for tomorrow", function()
  study.add("tasks", "Revise today's notes", "", "+1")
  study.notify("Revision task added")
end)
