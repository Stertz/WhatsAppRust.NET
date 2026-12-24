# Calls

`PlaceCallAsync` and `AnswerCallAsync` give a WebSocket that is the call: closing it hangs up. A session has one call at a time, with one person.

**Text messages are JSON.**

| You send | |
| --- | --- |
| `{"type":"mute","on":true}` | Mutes or not. Keep sending sound, even muted |
| `{"type":"video","on":true}` | Asks to show the camera, or stops it |
| `{"type":"keyframe"}` | Asks for a picture a decoder can start on |
| `{"type":"hangUp"}` | Ends the call |

| You receive | |
| --- | --- |
| `{"type":"state","state":"calling","callId":"..."}` | Then `ringing`, `connecting`, `active` and `ended`, the last one with a `reason` |
| `{"type":"muted","on":true}` | The other side muted or not |
| `{"type":"video","state":"on"}` | What the other side does about video |
| `{"type":"keyframe"}` | Send a picture a decoder can start on |

**Binary messages are media.** The first byte says which:

- Sound: 60 ms of mono samples at 16 kHz, 16 bits, little-endian (960 samples).
- Picture: an H.264 access unit in Annex B, after a header with whether a decoder can start on it (1 byte), the quarter turns that put it upright (1 byte), a spare byte and its time at 90 kHz (4 bytes, little-endian).

The values are in [bridge/src/calls.rs](../bridge/src/calls.rs).
