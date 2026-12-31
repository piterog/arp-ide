import json, os, sys
from pathlib import Path
from urllib.parse import quote
from gi.repository import Gio, GLib

paths = [Path(p).resolve(strict=True) for p in sys.argv[1:]]
legacy_fixture = bool(paths) and all(p.parent.parent == Path('/tmp') and p.parent.name.startswith('arp-poc-validation-') and p.name in ('repo', 'remote.git') for p in paths)
real_ssh_fixture = False
if os.environ.get('ARP_REAL_SSH_APPROVED') == '1' and os.environ.get('ARP_REAL_SSH_MANIFEST'):
    manifest_path = Path(os.environ['ARP_REAL_SSH_MANIFEST']).resolve(strict=True)
    manifest = json.loads(manifest_path.read_text())
    root = Path(manifest['root'])
    real_ssh_fixture = (
        root.resolve(strict=True) == root and root.parent == Path('/tmp')
        and root.name.startswith('arp-us1-ssh-') and manifest_path == root / 'manifest.json'
        and manifest['remote'] == 'git@github.com:piterog/test_arpi.git'
        and paths == [root / 'principal', root / 'secundario', root / 'principal']
    )
if not legacy_fixture and not real_ssh_fixture:
    raise SystemExit('Pastas de demonstração inválidas')
xml = '''<node><interface name="org.freedesktop.portal.FileChooser"><method name="OpenFile"><arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="a{sv}" direction="in"/><arg type="o" direction="out"/></method><property name="version" type="u" access="read"/></interface></node>'''
info = Gio.DBusNodeInfo.new_for_xml(xml).interfaces[0]
loop = GLib.MainLoop()
count = 0

def method(conn, sender, object_path, interface, name, parameters, invocation):
    global count
    if count >= len(paths):
        invocation.return_dbus_error('org.freedesktop.portal.Error.Failed', 'Nenhuma seleção preparada')
        return
    opts = parameters.unpack()[2]
    token = opts.get('handle_token')
    if not token or not token.replace('_','').isalnum():
        invocation.return_dbus_error('org.freedesktop.portal.Error.InvalidArgument', 'Token inválido')
        return
    path = '/org/freedesktop/portal/desktop/request/' + sender.lstrip(':').replace('.', '_') + '/' + token
    chosen = paths[count]
    count += 1
    invocation.return_value(GLib.Variant('(o)', (path,)))
    def reply():
        conn.emit_signal(None, path, 'org.freedesktop.portal.Request', 'Response', GLib.Variant('(ua{sv})', (0, {'uris': GLib.Variant('as', ['file://' + quote(str(chosen))])})))
        print('Seleção simulada:', chosen, flush=True)
        return False
    GLib.timeout_add(300, reply)

def prop(conn, sender, object_path, interface, prop):
    return GLib.Variant('u', 4)

def acquired(conn, name):
    conn.register_object('/org/freedesktop/portal/desktop', info, method, prop, None)
    print('Portal de teste pronto', flush=True)

Gio.bus_own_name(Gio.BusType.SESSION, 'org.freedesktop.portal.Desktop', Gio.BusNameOwnerFlags.NONE, acquired, None, lambda *args: loop.quit())
loop.run()
