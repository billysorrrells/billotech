# Open Generative AI Adapter Plan For Premiere First Command Center

Repo cloned for reference:

```text
C:\Users\Blahir Sorrells\.gemini\tmp\system32\vfx_tooling\video_lab\external\Open-Generative-AI
```

Upstream:

```text
https://github.com/Anil-matcha/Open-Generative-AI
```

## Role In This System

Open Generative AI should not be the Premiere controller. It should be a generation provider/reference engine.

Best fit:

```text
PPG indexed frames/stills
  -> AI reference pack
  -> Open Generative AI / Muapi-style provider
  -> generated insert shots, concept frames, motion references, lip-sync experiments
  -> dashboard indexes outputs
  -> Premiere bridge places outputs on V2/V3/V4 or as reference bins
```

## Why This Is The Right Boundary

The repo focuses on:

```text
image generation
image-to-image
text-to-video
image-to-video
lip sync
workflow builder
multi-image references
local model settings
Muapi submit/poll API pattern
```

Premiere-first work still needs:

```text
timeline placement
clip trimming
bins
markers
captions
audio mix
export queue
Premiere project state
```

Those belong in the local Premiere bridge / MCP layer.

## Adapter Contract

Add a provider slot:

```json
{
  "provider": "open_generative_ai",
  "mode": "reference_generation",
  "enabled": false,
  "base_url": "http://127.0.0.1:3000",
  "api_key_env": "MUAPI_API_KEY",
  "inputs": ["prompt", "reference_images", "aspect_ratio", "duration", "model"],
  "outputs": ["generated_media_url", "local_output_path", "thumbnail", "metadata"]
}
```

## Dashboard Buttons To Add Later

```text
Generate Reference Pack
Send Frames To Generator
Generate Insert Shot
Generate Background Plate
Generate Lip-Sync Test
Index Generated Output
Send Generated Output To Premiere
```

## Missing Before It Is Production Useful

```text
Do not install/run until API keys and model/provider choice are explicit.
Need provider credentials.
Need output downloader/indexer.
Need safety rules for voice/lip-sync assets.
Need Premiere bridge to place generated assets automatically.
```

