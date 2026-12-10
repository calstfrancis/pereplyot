"""Print every showing button in the Pereplyot windows that a screen reader would announce
without a name, one per line, then `buttons: N` and `unnamed: N` (with -v, every button and its
name too). Needs DBUS_SESSION_BUS_ADDRESS set to the app's session, with an a11y bus running."""

import sys
import time

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi  # noqa: E402

BUTTONS = {Atspi.Role.PUSH_BUTTON, Atspi.Role.TOGGLE_BUTTON, Atspi.Role.CHECK_BOX,
           Atspi.Role.RADIO_BUTTON, Atspi.Role.COMBO_BOX}


SEEN = []


def walk(node, path, out):
    try:
        role = node.get_role()
        states = node.get_state_set()
    except Exception:
        return
    if not states.contains(Atspi.StateType.SHOWING):
        return
    here = f"{path}/{node.get_role_name()}"
    if role in BUTTONS:
        SEEN.append(f"{here} {node.get_name()!r}")
        if not (node.get_name() or "").strip():
            out.append(here)
    for i in range(node.get_child_count()):
        child = node.get_child_at_index(i)
        if child is not None:
            walk(child, here, out)


def main():
    desktop = Atspi.get_desktop(0)
    app = None
    for _ in range(40):
        for i in range(desktop.get_child_count()):
            a = desktop.get_child_at_index(i)
            if a is not None and "pereplyot" in (a.get_name() or "").lower():
                app = a
        if app is not None:
            break
        time.sleep(0.25)
    if app is None:
        print("no application named pereplyot on that bus")
        sys.exit(2)
    out = []
    for i in range(app.get_child_count()):
        window = app.get_child_at_index(i)
        if window is not None:
            walk(window, window.get_name() or "window", out)
    for line in out:
        print(line)
    if "-v" in sys.argv:
        for line in SEEN:
            print("  seen", line)
    print(f"buttons: {len(SEEN)}")
    print(f"unnamed: {len(out)}")


main()
