# Speech output

Text is the default. Enable Windows speech under Voice and choose Find voices. Select an installed SAPI voice compatible with the sample language. Start with low volume and speed zero. Edit the sample or paste a reviewed non-sensitive reply and press Speak sample. Stop from the red bar or use Emergency stop. Speech never reads responses automatically.

The synthesis adapter requests asynchronous plain text, limits input to 500 characters and purges playback on cancellation. One voice operation owns the session. Recording and playback cannot overlap. Wait for speakers to fall silent before starting another input. There is no acoustic echo cancellation. If the desired Thai or English voice is absent, check Windows language options or stay in text mode. Some installed voices are unavailable through SAPI.

## Desktop · 0.5.0

Emergency stop cancels playback with the other outstanding work. Sample speech cannot confirm an action or change the permission profile.

## Real-time agent · 0.6.0

After enabling speech and selecting a voice, use Read result to speak the last verified fixed simulation label. The app does not automatically speak the objective or model output. Playback remains exclusive with microphone work.
