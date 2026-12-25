study.command("Mistakes: add", function()
  study.ask("subject | question | why it went wrong", function(v) if v ~= "" then study.append("mistakes", v) end end)
end)
study.command("Mistakes: review", function() study.show("Mistake log", study.lines("mistakes")) end)
