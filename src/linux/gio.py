"""Adaptador opcional para a sessão GIO. A UI principal não depende do GTK."""
import json
import sys
import gi
gi.require_version("Gtk", "3.0")
from gi.repository import Gio, GLib, Gtk


def android():
    return {v.get_activation_root().get_uri(): v
            for v in Gio.VolumeMonitor.get().get_volumes()
            if v.get_activation_root() and v.get_activation_root().get_uri_scheme() == "mtp"}


def connect(uri):
    target = Gio.File.new_for_uri(uri)
    operation = Gtk.MountOperation.new(None)
    loop = GLib.MainLoop()
    failures = []

    def completed(obj, result):
        try:
            obj.mount_enclosing_volume_finish(result)
        except GLib.Error as error:
            if not error.matches(Gio.io_error_quark(), Gio.IOErrorEnum.ALREADY_MOUNTED):
                failures.append(error)
        loop.quit()

    target.mount_enclosing_volume(Gio.MountMountFlags.NONE, operation, None, completed)
    loop.run()
    if failures:
        raise failures[0]
    path = target.get_path()
    if not path:
        raise RuntimeError("GVfs FUSE mount unavailable")
    print(path)


def open_with(path):
    file = Gio.File.new_for_path(path)
    dialog = Gtk.AppChooserDialog.new(None, Gtk.DialogFlags.MODAL, file)
    if dialog.run() == Gtk.ResponseType.OK:
        app = dialog.get_app_info()
        if app:
            app.launch([file], None)
    dialog.destroy()


if __name__ == "__main__":
    try:
        if sys.argv[1] == "list":
            print(json.dumps({
                "android": [(v.get_name(), uri) for uri, v in android().items()],
                "schemes": Gio.Vfs.get_default().get_supported_uri_schemes(),
            }))
        elif sys.argv[1] == "open":
            open_with(sys.argv[2])
        else:
            connect(sys.argv[2])
    except Exception as error:
        sys.exit(str(error))
