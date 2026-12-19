"""Teste do protocolo do portal com um seletor simulado em barramento privado."""
import os
import runpy
import sys
import subprocess
from pathlib import Path
from gi.repository import Gio, GLib

portal = runpy.run_path("packaging/linux/portal.py")
app = Path.home() / "picker"
app.write_text("""#!/bin/sh
case "$1" in
  --pick-open) exit 0 ;;
  --pick-many) printf 'file:///a%20b\nfile:///b\n' ;;
  --pick-save) echo "file:///tmp/$3" ;;
  --pick-folder) echo "file://$2" ;;
  *) exit 2 ;;
esac
""".replace("%20", "%%20"))
app.chmod(0o700)
server = subprocess.Popen([sys.executable, "-I", "-c", """
import runpy, sys
p = runpy.run_path("packaging/linux/portal.py")
p['choose'].__globals__['APP'] = sys.argv[1]
p['Gio'].bus_own_name(p['Gio'].BusType.SESSION, p['BUS'], p['Gio'].BusNameOwnerFlags.NONE, p['acquired'], None, None)
p['GLib'].MainLoop().run()
""", str(app)])
try:
    subprocess.run(["gdbus", "wait", "--session", "--timeout", "5", portal["BUS"]], check=True)
    bus = Gio.bus_get_sync(Gio.BusType.SESSION, None)

    def invoke(method, **options):
        args = GLib.Variant("(osssa{sv})", ("/request/test", "test.app", "", "Test", options))
        result = bus.call_sync(portal["BUS"], portal["OBJECT"],
                               "org.freedesktop.impl.portal.FileChooser", method, args,
                               GLib.VariantType.new("(ua{sv})"), Gio.DBusCallFlags.NONE, 3000, None)
        return result.unpack()

    assert invoke("OpenFile") == (1, {})
    assert invoke("OpenFile", multiple=GLib.Variant("b", True)) == (0, {"uris": ["file:///a%20b", "file:///b"]})
    assert invoke("SaveFile", current_name=GLib.Variant("s", "ok.txt")) == (0, {"uris": ["file:///tmp/ok.txt"]})
    assert invoke("SaveFile", current_name=GLib.Variant("s", "../escape")) == (2, {})
    assert invoke("SaveFiles", files=GLib.Variant("aay", [b"picker\0"])) == (0, {"uris": [(app.parent / "picker (1)").as_uri()]})
    print("Portal OK")
finally:
    server.terminate()
    server.wait()
