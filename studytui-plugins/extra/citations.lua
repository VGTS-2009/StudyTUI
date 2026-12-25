local function path() return study.dir .. "/files/references.bib" end
study.command("Citations: add", function()
  study.ask("key | authors (use 'and') | title | year", function(v)
    local k, a, t, y = v:match("^%s*([^|]-)%s*|%s*([^|]-)%s*|%s*([^|]-)%s*|%s*(%d+)%s*$")
    if not k or k == "" then return study.notify("Need: key | authors | title | year") end
    local f = assert(io.open(path(), "a"))
    f:write(string.format("@misc{%s,\n  author = {%s},\n  title = {%s},\n  year = {%s}\n}\n", k, a, t, y)); f:close()
    study.notify("Saved to " .. path())
  end)
end)
study.command("Citations: list", function()
  local out, f = {}, io.open(path())
  if f then for l in f:lines() do local t = l:match("title = {(.*)}"); if t then out[#out+1] = t end end; f:close() end
  study.show("References", out)
end)
