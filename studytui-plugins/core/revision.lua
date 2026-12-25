study.command("Plan spaced revision", function()
  study.ask("Topic to revise (days 1, 3, 7, 14)", function(t)
    if t == "" then return end
    for _, d in ipairs({1, 3, 7, 14}) do study.add("tasks", "Revise: " .. t, "", "+" .. d) end
    study.notify("4 revision tasks added")
  end)
end)
