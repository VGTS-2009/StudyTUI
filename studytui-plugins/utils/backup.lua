-- one dated copy of data.json per day, made the first time plugins load that day.
-- Not overwritten later in the day, so a mistake made today can still be undone from it.
local dst = study.dir .. "/backups/" .. os.date("%Y-%m-%d") .. ".json"
local exists = io.open(dst, "rb")
if exists then
  exists:close()
else
  local f = io.open(study.dir .. "/data.json", "rb")
  if f then
    local o = io.open(dst, "wb")
    if o then
      while true do local c = f:read(65536); if not c then break end; o:write(c) end
      o:close()
    end
    f:close()
  end
end
