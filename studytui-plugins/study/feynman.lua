study.command("Feynman check", function()
  study.ask("Topic", function(t)
    if t == "" then return end
    study.ask("Explain it in simple words", function(e)
      study.ask("What could you not explain? (empty = nothing)", function(g)
        study.append("feynman", os.date("%Y-%m-%d") .. " | " .. t .. " | " .. e .. " | gaps: " .. g)
        if g ~= "" then study.add("tasks", "Fill gap: " .. t .. " - " .. g, "", "+1") end
      end)
    end)
  end)
end)
