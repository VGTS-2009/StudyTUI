-- one dated copy of data.json per day, made when plugins load
local f = io.open(study.dir .. "/data.json", "rb")
if f then
  local body = f:read("a"); f:close()
  local o = io.open(study.dir .. "/backups/" .. os.date("%Y-%m-%d") .. ".json", "wb")
  if o then o:write(body); o:close() end
end
