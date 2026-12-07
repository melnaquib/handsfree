// handsfree highlight: click-through rectangles, each with an optional title and description,
// above all windows. It also exports io.github.melnaquib.handsfree.Windows, with which a client
// that cannot move the focus itself (Wayland: AT-SPI GrabFocus is refused) lists, activates and
// closes windows by process id and title; see the WINDOWS section below.
//
// GNOME's Mutter has no layer-shell, so the handsfree app cannot place or raise a window of its
// own. This extension draws the rectangles inside the Shell and exports a small D-Bus interface on
// the session bus: io.github.melnaquib.handsfree.Highlight with
//   Show(a((iiii)ss))  an array of ((x, y, w, h), title, descr); an empty string means none;
//                      replaces what is shown
//   SetStyle(ssiss)    border colour, fill colour (CSS rgba), border thickness in pixels,
//                      label text colour, label background colour
//   Hide()             clears everything
// The extension has no timers: the client calls Hide when the duration is over.
// GNOME 45+ module style. Works on Wayland and X11 sessions.

import Gio from 'gi://Gio';
import Meta from 'gi://Meta';
import St from 'gi://St';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

const BUS_NAME = 'io.github.melnaquib.handsfree.Highlight';
const OBJECT_PATH = '/io/github/melnaquib/handsfree/Highlight';

const WINDOWS_PATH = '/io/github/melnaquib/handsfree/Windows';

// WINDOWS: ListWindows() -> s            a JSON array of {pid, title, wm_class, focused, minimized}
//          Activate(u pid, s title) -> (b ok, s message)   brings the one matching window to the
//                                         front and gives it the keyboard focus
//          Close(u pid, s title) -> (b ok, s message)      asks the one matching window to close
// A pid of 0 matches any process; an empty title matches any title. The title matches exactly, or
// failing that as a part. More than one match is refused, never the first of them. Like the
// highlight interface, any process on the session bus can call this: one user, one trust domain.
const WINDOWS_XML = `
<node>
  <interface name="io.github.melnaquib.handsfree.Windows">
    <method name="ListWindows">
      <arg type="s" name="windows" direction="out"/>
    </method>
    <method name="Activate">
      <arg type="u" name="pid" direction="in"/>
      <arg type="s" name="title" direction="in"/>
      <arg type="b" name="ok" direction="out"/>
      <arg type="s" name="message" direction="out"/>
    </method>
    <method name="Close">
      <arg type="u" name="pid" direction="in"/>
      <arg type="s" name="title" direction="in"/>
      <arg type="b" name="ok" direction="out"/>
      <arg type="s" name="message" direction="out"/>
    </method>
  </interface>
</node>`;

const WINDOW_TYPES = [Meta.WindowType.NORMAL, Meta.WindowType.DIALOG, Meta.WindowType.MODAL_DIALOG];
const MAX_WINDOWS = 200;

class WindowControl {
    _windows() {
        return global.get_window_actors()
            .map(actor => actor.meta_window)
            .filter(window => window && WINDOW_TYPES.includes(window.get_window_type()));
    }

    ListWindows() {
        const focus = global.display.focus_window;
        const list = this._windows().slice(0, MAX_WINDOWS).map(window => ({
            pid: window.get_pid(),
            title: plain(window.get_title(), MAX_TITLE),
            wm_class: plain(window.get_wm_class(), MAX_TITLE),
            focused: window === focus,
            minimized: window.minimized,
        }));
        return JSON.stringify(list);
    }

    // The one window that matches, or {error}.
    _find(pid, title) {
        title = plain(title, MAX_TITLE);
        let found = this._windows().filter(window => pid === 0 || window.get_pid() === pid);
        if (title !== '') {
            const exact = found.filter(window => window.get_title() === title);
            found = exact.length > 0
                ? exact
                : found.filter(window => (window.get_title() ?? '').includes(title));
        }
        if (found.length === 0)
            return {error: 'no window matches'};
        if (found.length > 1)
            return {error: `${found.length} windows match; give the process id or a longer title`};
        return {window: found[0]};
    }

    Activate(pid, title) {
        const {window, error} = this._find(pid, title);
        if (error)
            return [false, error];
        try {
            if (Main.overview.visible)
                Main.overview.hide();
            if (window.minimized)
                window.unminimize();
            Main.activateWindow(window, global.get_current_time());
            return [true, `activated ${plain(window.get_title(), MAX_TITLE)}`];
        } catch (e) {
            return [false, `activate failed: ${e}`];
        }
    }

    Close(pid, title) {
        const {window, error} = this._find(pid, title);
        if (error)
            return [false, error];
        try {
            window.delete(global.get_current_time());
            return [true, `asked ${plain(window.get_title(), MAX_TITLE)} to close`];
        } catch (e) {
            return [false, `close failed: ${e}`];
        }
    }
}

const INTERFACE_XML = `
<node>
  <interface name="io.github.melnaquib.handsfree.Highlight">
    <method name="Show">
      <arg type="a((iiii)ss)" name="items" direction="in"/>
    </method>
    <method name="SetStyle">
      <arg type="s" name="border" direction="in"/>
      <arg type="s" name="fill" direction="in"/>
      <arg type="i" name="thickness" direction="in"/>
      <arg type="s" name="text" direction="in"/>
      <arg type="s" name="background" direction="in"/>
    </method>
    <method name="Hide"/>
  </interface>
</node>`;

// The brand orange and its dark text (the same as brand/themes/handsfree.toml), used until the
// client sends a style and whenever it sends something that is not a colour.
const DEFAULT_STYLE = {
    border: 'rgba(255, 106, 19, 1.000)',
    fill: 'rgba(255, 106, 19, 0.188)',
    thickness: 3,
    text: 'rgba(26, 26, 26, 1.000)',
    background: 'rgba(255, 106, 19, 0.949)',
};

// Any process on the session bus can call this interface, so a style value is used only when it
// has the exact shape the client writes. It goes into a CSS string and must not carry more.
const COLOUR = /^rgba\(\s*\d{1,3}\s*,\s*\d{1,3}\s*,\s*\d{1,3}\s*,\s*(?:0|1|0?\.\d+|1\.0+)\s*\)$/;

const MAX_ITEMS = 100;
const MAX_TITLE = 200;
const MAX_DESCR = 500;
const LABEL_WIDTH = 360;

function colour(value, fallback) {
    return typeof value === 'string' && COLOUR.test(value) ? value : fallback;
}

// Text is shown as plain text; control characters become spaces and the length is capped.
function plain(text, max) {
    const clean = String(text ?? '').replace(/[\u0000-\u001f\u007f]/g, ' ');
    const chars = Array.from(clean);
    return chars.length <= max ? clean : chars.slice(0, max - 1).join('') + '…';
}

export default class HandsfreeHighlight extends Extension {
    enable() {
        this._style = {...DEFAULT_STYLE};
        // One entry per item shown, reused between calls: {box, label, title, descr}.
        this._pool = [];

        this._dbus = Gio.DBusExportedObject.wrapJSObject(INTERFACE_XML, this);
        this._dbus.export(Gio.DBus.session, OBJECT_PATH);
        this._windows = Gio.DBusExportedObject.wrapJSObject(WINDOWS_XML, new WindowControl());
        this._windows.export(Gio.DBus.session, WINDOWS_PATH);
        this._ownerId = Gio.bus_own_name_on_connection(
            Gio.DBus.session, BUS_NAME, Gio.BusNameOwnerFlags.NONE, null, null);
    }

    disable() {
        if (this._ownerId) {
            Gio.bus_unown_name(this._ownerId);
            this._ownerId = null;
        }
        if (this._dbus) {
            this._dbus.unexport();
            this._dbus = null;
        }
        if (this._windows) {
            this._windows.unexport();
            this._windows = null;
        }
        for (const entry of this._pool ?? []) {
            Main.layoutManager.removeChrome(entry.box);
            Main.layoutManager.removeChrome(entry.label);
            entry.box.destroy();
            entry.label.destroy();
        }
        this._pool = [];
    }

    // Widgets that draw nothing of their own to the input region: the pointer and keyboard go
    // straight to the window below. Not reactive, out of struts and fullscreen tracking.
    _chrome(widget) {
        try {
            Main.layoutManager.addTopChrome(widget, {
                affectsInputRegion: false,
                affectsStruts: false,
                trackFullscreen: false,
            });
        } catch (e) {
            // GNOME Shell 50 does not know `affectsInputRegion`: add the widget with the
            // options it knows, then take it out of the input region again if it was put in.
            Main.layoutManager.addTopChrome(widget, {
                affectsStruts: false,
                trackFullscreen: false,
            });
            try {
                Main.layoutManager.untrackChrome(widget);
            } catch (_e) {
                // Not tracked: nothing to remove.
            }
        }
    }

    _newEntry() {
        const box = new St.Widget({
            name: 'handsfree-highlight',
            reactive: false,
            can_focus: false,
            track_hover: false,
            visible: false,
        });
        const title = new St.Label({reactive: false, can_focus: false});
        const descr = new St.Label({reactive: false, can_focus: false});
        for (const text of [title, descr]) {
            text.clutter_text.line_wrap = true;
            text.clutter_text.ellipsize = 0; // Pango.EllipsizeMode.NONE
        }
        const label = new St.BoxLayout({
            name: 'handsfree-highlight-label',
            vertical: true,
            reactive: false,
            can_focus: false,
            track_hover: false,
            visible: false,
        });
        label.add_child(title);
        label.add_child(descr);
        this._chrome(box);
        this._chrome(label);
        return {box, label, title, descr};
    }

    // D-Bus method SetStyle(ssiss): remember the style for the next Show.
    SetStyle(border, fill, thickness, text, background) {
        const t = Number.isInteger(thickness) ? Math.min(Math.max(thickness, 1), 32) : 3;
        this._style = {
            border: colour(border, DEFAULT_STYLE.border),
            fill: colour(fill, DEFAULT_STYLE.fill),
            thickness: t,
            text: colour(text, DEFAULT_STYLE.text),
            background: colour(background, DEFAULT_STYLE.background),
        };
    }

    // D-Bus method Show(a((iiii)ss)): replace what is shown by these items.
    Show(items) {
        if (!this._pool || !Array.isArray(items))
            return;
        const valid = items
            .filter(item => Array.isArray(item) && Array.isArray(item[0]) &&
                item[0].length === 4 && item[0][2] > 0 && item[0][3] > 0)
            .slice(0, MAX_ITEMS);
        while (this._pool.length < valid.length)
            this._pool.push(this._newEntry());

        const s = this._style;
        valid.forEach((item, i) => {
            const [[x, y, w, h], titleText, descrText] = item;
            const entry = this._pool[i];
            entry.box.set_style(
                `border: ${s.thickness}px solid ${s.border}; background-color: ${s.fill};`);
            entry.box.set_position(x, y);
            entry.box.set_size(w, h);
            entry.box.show();
            this._placeLabel(entry, x, y, w, plain(titleText, MAX_TITLE), plain(descrText, MAX_DESCR));
        });
        for (let i = valid.length; i < this._pool.length; i++) {
            this._pool[i].box.hide();
            this._pool[i].label.hide();
        }
    }

    // The label sits above its rectangle; inside it, at the top left, when there is no room above.
    _placeLabel(entry, x, y, w, titleText, descrText) {
        const s = this._style;
        if (titleText === '' && descrText === '') {
            entry.label.hide();
            return;
        }
        entry.label.set_style(
            `background-color: ${s.background}; padding: 4px 6px; border-radius: 2px; ` +
            `max-width: ${LABEL_WIDTH}px;`);
        entry.title.set_style(`color: ${s.text}; font-weight: bold;`);
        entry.descr.set_style(`color: ${s.text}; font-size: 90%;`);
        entry.title.text = titleText;
        entry.title.visible = titleText !== '';
        entry.descr.text = descrText;
        entry.descr.visible = descrText !== '';
        const [, natural] = entry.label.get_preferred_height(-1);
        const above = y - natural;
        if (above >= 0)
            entry.label.set_position(x, above);
        else
            entry.label.set_position(x + s.thickness, y + s.thickness);
        entry.label.show();
    }

    // D-Bus method Hide(): hide everything. Harmless when nothing is shown.
    Hide() {
        for (const entry of this._pool ?? []) {
            entry.box.hide();
            entry.label.hide();
        }
    }
}
