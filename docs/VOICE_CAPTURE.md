# Voice input · 0.6.0

Open Voice with Brain online. Start with Synthetic tone and Fixture. A generated tone runs through the same energy gate as the microphone. The mixed-language response is scripted. WAV accepts a trusted local file of at most 2 MB and 20 seconds, uncompressed mono PCM16 at 16, 24, 44.1 or 48 kHz. Select a real local decoder to recognize speech.

On a validated Windows machine, use Settings → Privacy & security → Microphone and check desktop app permission. In Voice select Microphone, enable WASAPI for the launch, refresh, choose the intended input and its supported rate. Choose a decoder and confirm recording. Hold to talk, release to finish. A pause may end the utterance first. Check the red status on every page. It covers processing as well as recording. Stop or Emergency stop discards pending results.

Hands-free requires its own switch and Start. It accepts local decoders only and expires after five minutes. Stay focused. Loss of focus requests cancellation and a missing UI heartbeat expires the input loop after two seconds. Disconnect, overflow or denial requires fresh selection and consent. Never rely on automatic device switching. Try 48 kHz after a format error.

Each new speech segment replaces the previous draft and cancels pending simulated work. Review freezes input. Correct the final before sending it. See [transcription](SPEECH_TO_TEXT.md) and [privacy](VOICE_PRIVACY.md).

## Desktop · 0.5.0

New speech still invalidates active plans. Emergency stop clears the input session alongside the virtual queue. The optional intervention monitor may cancel push-to-talk on physical input.

## Real-time agent · 0.6.0

Speech onset invalidates an active plan. Review the final before starting a new task. Stop capture with the voice banner or cancel all work with Emergency stop. The real-time Voice scenario uses synthetic events only.
