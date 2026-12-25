-- Attachments, formulae and Google Drive sync (sync needs rclone)
local REMOTE = "gdrive:studytui"   -- rclone remote name : folder

local q = function(s) return study.q(s) end
local function note()
  if not study.current then study.notify("Select a note first (Notes tab)") end
  return study.current
end
local function append(n, text)
  local f = assert(io.open(n.path, "a")); f:write("\n" .. text .. "\n"); f:close()
end

local function attach(kind, exts)
  local n = note(); if not n then return end
  study.ask("Path to " .. kind, function(path)
    path = path:gsub("^%s*['\"]?", ""):gsub("['\"]?%s*$", ""):gsub("^~", os.getenv("HOME") or os.getenv("USERPROFILE"))
    local ext = (path:match("%.(%w+)$") or ""):lower()
    if not exts[ext] then return study.notify("Not a " .. kind .. " file") end
    local src = io.open(path, "rb")
    if not src then return study.notify("File not found: " .. path) end
    local name = os.time() .. "-" .. path:match("[^/\\]+$"):gsub("[^%w%.%-_]", "_")
    local out = io.open(study.dir .. "/files/" .. name, "wb")
    if not out then src:close(); return study.notify("Cannot write to files folder") end
    -- copy in 64 KB chunks: a big PDF is never held in memory at once
    while true do
      local chunk = src:read(65536)
      if not chunk then break end
      out:write(chunk)
    end
    src:close(); out:close()
    append(n, "[" .. kind .. "](../files/" .. name .. ")")
    study.notify("Attached " .. name)
  end)
end

study.command("Attach picture", function() attach("picture", {png=1, jpg=1, jpeg=1, gif=1, webp=1}) end)
study.command("Attach PDF", function() attach("PDF", {pdf=1}) end)

study.command("Open attachment", function()
  local n = note(); if not n then return end
  local f = io.open(n.path); if not f then return study.notify("Note has no attachments") end
  local files, menu = {}, {}
  for line in f:lines() do
    for name in line:gmatch("%]%(%.%./files/([%w%.%-_]+)%)") do
      files[#files+1] = name; menu[#menu+1] = #files .. "=" .. name:gsub("^%d+%-", "")
    end
  end
  f:close()
  local function open(i)
    if files[i] then study.open(study.dir .. "/files/" .. files[i]) end
  end
  if #files == 0 then study.notify("Note has no attachments")
  elseif #files == 1 then open(1)
  else study.ask("Number: " .. table.concat(menu, "  "), function(v) open(tonumber(v)) end) end
end)

local sym = {alpha="α",beta="β",gamma="γ",delta="δ",Delta="Δ",epsilon="ε",theta="θ",lambda="λ",mu="μ",pi="π",
  rho="ρ",sigma="σ",Sigma="Σ",phi="φ",omega="ω",Omega="Ω",sum="Σ",int="∫",sqrt="√",infty="∞",times="×",cdot="·",
  pm="±",leq="≤",geq="≥",neq="≠",approx="≈",to="→",partial="∂",nabla="∇"}
local sup = {["0"]="⁰",["1"]="¹",["2"]="²",["3"]="³",["4"]="⁴",["5"]="⁵",["6"]="⁶",["7"]="⁷",["8"]="⁸",["9"]="⁹",n="ⁿ",["+"]="⁺",["-"]="⁻"}
local sub = {["0"]="₀",["1"]="₁",["2"]="₂",["3"]="₃",["4"]="₄",["5"]="₅",["6"]="₆",["7"]="₇",["8"]="₈",["9"]="₉"}
local function pretty(t)
  t = t:gsub("\\frac(%b{})(%b{})", function(a, b) return "(" .. a:sub(2,-2) .. ")/(" .. b:sub(2,-2) .. ")" end)
  t = t:gsub("\\(%a+)", function(w) return sym[w] or ("\\" .. w) end)
  t = t:gsub("%^{?([%dn%+%-])}?", sup):gsub("_{?(%d)}?", sub)
  return t
end
study.command("Add formula (LaTeX)", function()
  local n = note(); if not n then return end
  study.ask("Formula, e.g. E = mc^2", function(v)
    if v == "" then return end
    append(n, pretty(v) .. "\n$$" .. v .. "$$")
    study.notify("Added: " .. pretty(v))
  end)
end)

local function sync(from, to, label)
  local cmd = "rclone copy " .. q(from) .. " " .. q(to) ..
    " --update --include " .. q("/data.json") .. " --include " .. q("/notes/**") .. " --include " .. q("/files/**") .. " --include " .. q("/themes/**") ..
    " --backup-dir " .. q((to == REMOTE and REMOTE .. "-backup" or study.dir .. "-backup") .. "/" .. os.date("%Y%m%d-%H%M%S")) .. " 2>&1"
  local p = io.popen(cmd); local out = p:read("a")
  if p:close() then
    if to == study.dir then study.reload() end
    study.notify(label .. " finished")
  else study.notify(label .. " failed: " .. (out:match("[^\n]+") or "is rclone installed?")) end
end
study.command("Drive: push (upload)", function() sync(study.dir, REMOTE, "Upload") end)
study.command("Drive: pull (download)", function() sync(REMOTE, study.dir, "Download") end)
