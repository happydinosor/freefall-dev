# Persistent configuration

On Windows the app writes %LOCALAPPDATA%/Freefall/settings.json. Schema 2 stores the three AI profiles and rates, language, theme, approval and demo voice preferences, exclusions, masks, frame settings, transmission interval and daily limits. It uses a temporary file in the same folder, syncs the file and replaces the target atomically.

No capture source, consent, screen data, instruction, transcript, observation, provider response or API key field is serialized. Enter credentials only in the masked key field. Model IDs and URLs are ordinary configuration. Never embed secrets in them. The client rejects saved endpoint URLs with query strings, fragments or user information. See [privacy](PRIVACY.md).

Startup always selects synthetic mode with capture stopped and Local only enabled. Sending a frame and enabling cloud destinations both require fresh choices. A missing file starts with defaults. The migration accepts a two-role schema 1 file and adds a fixture vision profile and capture defaults. Phase 3 itself did not write settings. An unreadable or unsupported schema is preserved. Capture is blocked until you repair the file. Close the app and back up the file before renaming it to restore defaults. The usage database and Windows credentials are separate.

## Packaging decision

The downloadable ZIP retains the Rust executable, reviewed upstream Python sources and setup.cmd. The script checks required files, Python 3.12 x64, pip dependency consistency and imports. Embedding Python would remove the initial runtime prerequisite but requires maintaining a separate distribution, Windows extensions and security updates. This prototype keeps the isolated virtual environment. It is not a fully portable offline installer.

## Voice · 0.4.0

Schema 2 is unchanged. WASAPI, voice configuration, local model paths, transcripts, cloud consent, speech output and native screen enablement are launch-only. Only the original simulated voice preferences persist.

## Desktop · 0.5.0

Execution permissions use memory only. Simulation is the startup profile. Hotkeys, intervention monitoring and UIA are off until explicit selection. Neither control profile has a stored unlock switch.

## Real-time agent · 0.6.0

AI profiles now has a per-task stage ceiling and minimum interval. These reset to three and 500 ms on launch. Schema 2 and the defaults for consent, monitoring, execution and Local only are unchanged.
