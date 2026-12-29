-- najm's Yazi: no lines, room to breathe, and the preview on a card of its own.
-- Colours come from flavors/najm.yazi, which najm rewrites on every wallpaper change.

-- ── three columns: where you were, where you are, what it is ──
local build = Tab.build
Tab.build = function(self, ...)
	local c = self._chunks
	self._base = ya.list_merge(self._base or {}, {
		ui.Fill(c[3]:pad(ui.Pad(1, 1, 1, 0))):style(ui.Style():bg(th.status.overall:bg())),
	})
	self._chunks = {
		c[1]:pad(ui.Pad.y(1)),
		c[2]:pad(ui.Pad.y(1)),
		c[3]:pad(ui.Pad(2, 1, 2, 2)),
	}
	build(self, ...)
end
function Rail:redraw() return {} end

-- ── the path, the folder you're in standing out ──
function Header:cwd()
	local max = self._area.w - self._right_width - 6
	if max <= 0 then
		return ""
	end
	local path = ya.readable_path(tostring(self._current.cwd))
	local before, here = path:match("^(.*/)([^/]+)$")
	if not before then
		before, here = "", path
	end
	local main = Status.style(self).main
	here = ui.truncate(here .. self:flags(), { max = max })
	before = ui.truncate(before:gsub("/", " / "), { max = math.max(0, max - ui.width(here)), rtl = true })
	return ui.Line {
		" ",
		ui.Span("\u{e0b6}"):fg(main:bg()),
		ui.Span("\u{f07c}"):style(main),
		ui.Span("\u{e0b4}"):fg(main:bg()),
		" ",
		ui.Span(before):style(th.mgr.border_style),
		ui.Span(here):style(th.mgr.cwd),
	}
end

-- ── size and date beside every file ──
function Linemode:najm()
	local size = self._file:size()
	local time = math.floor(self._file.cha.mtime or 0)
	local date = ""
	if time > 0 then
		date = os.date(os.date("%Y", time) == os.date("%Y") and "%d %b %H:%M" or "%d %b  %Y", time)
	end
	return ui.Span(string.format("%s  %12s", size and ya.readable_size(size) or "", date)):style(th.mgr.border_style)
end
local solo = Linemode.solo
function Linemode:solo()
	if self._file.in_current and cx.active.pref.linemode == "none" then
		return ui.Line { " ", self:najm() }
	end
	return solo(self)
end

-- ── below: where a link points ──
Status:children_add(function(self)
	local h = self._current.hovered
	return h and h.link_to and ui.Span("  \u{f061}  " .. tostring(h.link_to)):style(th.mgr.symlink_target) or ""
end, 3300, Status.LEFT)
