# Updating Overbright

The launcher can tell you when a newer Overbright has been released and, for a copy you unpacked yourself, install it.
It is off until you allow it, and it only ever changes Overbright's own program files.

## The check

- **The question.** The first time the launcher's main page opens after this feature arrived, it asks "Check for new
  versions when Overbright starts?" Answer Yes or No (the keyboard and the controller work as everywhere in the
  launcher). Escape closes the question without an answer; it comes back at the next start.
- **No is no.** Until you have answered, and when the answer is No, the launcher makes no network request at all.
- **What is sent.** With the check on, once per start and in the background, the launcher asks GitHub for the public list
  of Overbright's releases. Nothing else is sent: no account, no identifier, no body. GitHub sees the address the request
  comes from, as for any web request. If the check fails, the launcher carries on and only writes a line to its log.
- **Switching it off (or on) again.** Settings › Advanced › **New versions**, at any time. For a single run,
  start the launcher with the environment variable `OVERBRIGHT_NO_UPDATE_CHECK=1`.

When a newer release exists, the main page says "Overbright X.Y.Z is available" with **Release notes**, which opens the
release page in your browser.

## Installing

If you installed Overbright from a package manager, the launcher only tells you that a new version exists; the package
manager does the updating.

For a copy you unpacked yourself, a button next to the notice downloads the release for your system. The download is
checked against the checksums published with the release; if it does not match, nothing is installed. The new version is
unpacked into a new folder next to the current one. Your saves, settings, mods and the asset cache are not touched, and a
portable install's `data` folder is copied across. **Start the new version** then starts it and closes the old launcher.

## The old version stays until the new one has run

The old folder is not removed when the new one is unpacked. It stays until the new version has started the game once; the
next time the new launcher starts, the old folder is removed. (On Windows a folder whose program is still running cannot be
removed; it is tried again at the next start.) Your portable `data` folder in the old folder is left where it is.

If the new version does not start, the launcher's recovery page offers **Go back to Overbright X.Y.Z**: it starts the old
version, which then removes the new folder.

More detail: [the launcher](../launcher.md#updates).
