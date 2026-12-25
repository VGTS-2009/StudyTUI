-- Cards are note lines written as:  question :: answer
study.command("Flashcard quiz (selected note)", function()
  if not study.current then return study.notify("Open the Notes tab and select a note first") end
  local cards, f = {}, io.open(study.current.path)
  if f then
    for line in f:lines() do
      local a, b = line:match("^(.-)%s*::%s*(.+)$")
      if a then cards[#cards+1] = {a, b} end
    end
    f:close()
  end
  if #cards == 0 then return study.notify("No 'question :: answer' lines in this note") end
  local function step(i, last)
    if not cards[i] then return study.notify(last .. "Quiz done") end
    study.ask(cards[i][1], function()
      local shown = "Answer: " .. cards[i][2] .. ". "
      study.notify(shown); step(i + 1, shown)
    end)
  end
  step(1, "")
end)
