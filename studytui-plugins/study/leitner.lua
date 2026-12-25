study.command("Leitner: review selected note", function()
  if not study.current then return study.notify("Select a note first") end
  local box, due, cards = {}, {}, {}
  for _, l in ipairs(study.lines("leitner")) do local q, b, d = l:match("^(.-)\t(%d)\t(%S+)$"); if q then box[q], due[q] = tonumber(b), d end end
  local today = os.date("%Y-%m-%d")
  local f = io.open(study.current.path)
  if not f then return study.notify("This note is empty") end
  for l in f:lines() do
    local q, a = l:match("^(.-)%s*::%s*(.+)$")
    if q and (due[q] or "") <= today then cards[#cards+1] = {q, a} end
  end
  f:close()
  local function save()
    local out = {}; for q, b in pairs(box) do out[#out+1] = q .. "\t" .. b .. "\t" .. due[q] end
    study.write("leitner", out)
  end
  local function step(i)
    local c = cards[i]; if not c then return study.notify("No more cards due") end
    study.ask(c[1] .. " (Enter to reveal)", function()
      study.ask(c[2] .. " | correct? y/n", function(v)
        box[c[1]] = v == "y" and math.min((box[c[1]] or 1) + 1, 5) or 1
        due[c[1]] = os.date("%Y-%m-%d", os.time() + ({1,2,4,8,16})[box[c[1]]] * 86400)
        save(); step(i + 1)
      end)
    end)
  end
  step(1)
end)
