-- needs git; add a PRIVATE remote yourself to enable push
study.command("Git: save version", function()
  local git = "git -C " .. study.q(study.dir) .. " "
  local function run(args)
    local p = io.popen(git .. args .. " 2>&1"); local out = p:read("a")
    return p:close(), out
  end
  for _, a in ipairs({"init -q", "add data.json notes files"}) do
    local ok, out = run(a); if not ok then return study.notify("Git failed: " .. (out:match("[^\n]+") or a)) end
  end
  if not run("diff --cached --quiet") then
    local ok, out = run("commit -qm studytui"); if not ok then return study.notify("Git failed: " .. (out:match("[^\n]+") or "commit")) end
  end
  local _, remote = run("remote")
  if remote:match("%S") then
    if study.os ~= "windows" then git = "GIT_TERMINAL_PROMPT=0 " .. git end
    if not run("push -q -u origin HEAD") then return study.notify("Saved locally, push failed") end
  end
  study.notify("Version saved")
end)
