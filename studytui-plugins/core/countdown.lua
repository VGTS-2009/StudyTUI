study.home(function()
  return "Open tasks: " .. #(function()
    local t = {}
    for _, v in ipairs(study.data.tasks) do if v.done ~= "1" then t[#t+1] = v end end
    return t
  end)()
end)
study.command("Add revision task for tomorrow", function()
  study.add("tasks", "Revise today's notes", "", "+1")
  study.notify("Revision task added")
end)
