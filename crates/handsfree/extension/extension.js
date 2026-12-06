// handsfree highlight: a click-through rectangle above all windows.
//
// GNOME's Mutter has no layer-shell, so the handsfree app cannot place or raise a window of its
// own. This extension draws the rectangle inside the Shell and exports a small D-Bus interface on
// the session bus: io.github.melnaquib.handsfree.Highlight with Show(x, y, w, h) and Hide().
// GNOME 45+ module style. Works on Wayland and X11 sessions.

import Gio from 'gi://Gio';
import St from 'gi://St';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

const BUS_NAME = 'io.github.melnaquib.handsfree.Highlight';
const OBJECT_PATH = '/io/github/melnaquib/handsfree/Highlight';

const INTERFACE_XML = `
<node>
  <interface name="io.github.melnaquib.handsfree.Highlight">
    <method name="Show">
      <arg type="i" name="x" direction="in"/>
      <arg type="i" name="y" direction="in"/>
      <arg type="i" name="w" direction="in"/>
      <arg type="i" name="h" direction="in"/>
    </method>
    <method name="Hide"/>
  </interface>
</node>`;

export default class HandsfreeHighlight extends Extension {
    enable() {
        // Not reactive: the pointer and keyboard go straight to the window below.
        this._widget = new St.Widget({
            name: 'handsfree-highlight',
            reactive: false,
            can_focus: false,
            track_hover: false,
            visible: false,
            style: 'border: 3px solid rgba(255, 140, 0, 0.95); background-color: rgba(255, 140, 0, 0.15);',
        });
        // affectsInputRegion: false keeps the widget out of the Shell's input region, so clicks pass
        // through it. It also stays out of struts and fullscreen tracking.
        Main.layoutManager.addTopChrome(this._widget, {
            affectsInputRegion: false,
            affectsStruts: false,
            trackFullscreen: false,
        });

        this._dbus = Gio.DBusExportedObject.wrapJSObject(INTERFACE_XML, this);
        this._dbus.export(Gio.DBus.session, OBJECT_PATH);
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
        if (this._widget) {
            Main.layoutManager.removeChrome(this._widget);
            this._widget.destroy();
            this._widget = null;
        }
    }

    // D-Bus method Show(x, y, w, h): position the rectangle in stage coordinates and show it.
    Show(x, y, w, h) {
        if (!this._widget || w <= 0 || h <= 0)
            return;
        this._widget.set_position(x, y);
        this._widget.set_size(w, h);
        this._widget.show();
    }

    // D-Bus method Hide(): hide the rectangle. Harmless when nothing is shown.
    Hide() {
        if (this._widget)
            this._widget.hide();
    }
}
