"""Ponte opcional entre xdg-desktop-portal e o seletor GPUI do Rustfiles."""
import os
from pathlib import Path
from gi.repository import Gio, GLib

BUS = "org.freedesktop.impl.portal.desktop.rustfiles"
OBJECT = "/org/freedesktop/portal/desktop"
APP = "/usr/bin/rustfiles"
METHODS = ("OpenFile", "SaveFile", "SaveFiles")
METHOD_XML = """<method name="{}">
<arg type="o" direction="in"/><arg type="s" direction="in"/>
<arg type="s" direction="in"/><arg type="s" direction="in"/>
<arg type="a{{sv}}" direction="in"/><arg type="u" direction="out"/>
<arg type="a{{sv}}" direction="out"/></method>"""
XML = ('<node><interface name="org.freedesktop.impl.portal.FileChooser">'
       + ''.join(METHOD_XML.format(m) for m in METHODS)
       + '</interface><interface name="org.freedesktop.impl.portal.Request">'
       + '<method name="Close"/></interface></node>')
CHOOSER, REQUEST = Gio.DBusNodeInfo.new_for_xml(XML).interfaces


def decode(raw):
    return os.fsdecode(bytes(raw).removesuffix(b"\0"))


def filename(name):
    if not name or name in (".", "..") or "/" in name or any(ord(c) < 32 for c in name):
        raise ValueError("invalid filename")
    return name


def arguments(method, options):
    folder = decode(options.get("current_folder", []))
    name = ""
    if method == "SaveFile":
        mode = "save"
        current = decode(options.get("current_file", []))
        if current.startswith("/"):
            folder, name = os.path.split(current)
        name = options.get("current_name") or name
        if name:
            filename(name)
    elif method == "SaveFiles":
        mode = "folder"
    elif options.get("directory"):
        mode = "folders" if options.get("multiple") else "folder"
    else:
        mode = "many" if options.get("multiple") else "open"
    if not folder.startswith("/") or not os.path.isdir(folder):
        folder = str(Path.home())
    return [APP, "--pick-" + mode, folder, name]


def destinations(uri, files):
    folder = Path(Gio.File.new_for_uri(uri).get_path())
    result = []
    for raw in files:
        entry = Path(filename(decode(raw)))
        target = folder / entry
        for index in range(1, 10001):
            if target not in result and not os.path.lexists(target):
                result.append(target)
                break
            target = folder / f"{entry.stem} ({index}){entry.suffix}"
        else:
            raise ValueError("too many conflicts")
    return [p.as_uri() for p in result]


def reply(call, code, uris=None):
    result = {"uris": GLib.Variant("as", uris)} if uris else {}
    call.return_value(GLib.Variant("(ua{sv})", (code, result)))


def choose(bus, sender, path, interface, method, args, call):
    handle, app_id, parent, title, options = args.unpack()
    cancelled = False

    def close(connection, caller, obj, iface, member, params, request):
        nonlocal cancelled
        if caller != sender:
            request.return_dbus_error("org.freedesktop.DBus.Error.AccessDenied", "Wrong caller")
            return
        cancelled = True
        child.force_exit()
        request.return_value(None)

    def done(process, result):
        bus.unregister_object(registration)
        try:
            _, output, _ = process.communicate_utf8_finish(result)
            if cancelled:
                return reply(call, 1)
            if not process.get_successful():
                return reply(call, 2)
            uris = output.splitlines()
            if not uris:
                return reply(call, 1)
            if not all(uri.startswith("file:///") for uri in uris):
                return reply(call, 2)
            if method == "SaveFiles":
                uris = destinations(uris[0], options["files"])
            return reply(call, 0, uris)
        except (GLib.Error, OSError, ValueError, KeyError, TypeError):
            return reply(call, 2)

    try:
        argv = arguments(method, options)
        registration = bus.register_object(handle, REQUEST, close)
    except (GLib.Error, ValueError, OSError):
        return reply(call, 2)
    try:
        child = Gio.Subprocess.new(argv, Gio.SubprocessFlags.STDOUT_PIPE)
        child.communicate_utf8_async(None, None, done)
    except GLib.Error:
        bus.unregister_object(registration)
        reply(call, 2)


def acquired(bus, name):
    bus.register_object(OBJECT, CHOOSER, choose)


if __name__ == "__main__":
    loop = GLib.MainLoop()
    Gio.bus_own_name(Gio.BusType.SESSION, BUS, Gio.BusNameOwnerFlags.NONE,
                     acquired, None, lambda *_: loop.quit())
    loop.run()
