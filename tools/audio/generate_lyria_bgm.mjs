#!/usr/bin/env node
/**
 * Google Lyria RealTime (`lyria-realtime-exp`) BGM generator for Wuxing Auto-Chess.
 * Uses the verified `bgm-bed` skill recipe:
 *   - High-register instrument prompts + brightness >= 0.90 (avoids Lyria bass drone)
 *   - Collects exact PCM byte count (48kHz stereo 16-bit) and encodes to Vorbis .ogg via ffmpeg
 *
 * Usage:
 *   export GEMINI_API_KEY="your-key"
 *   npm install @google/genai
 *   node tools/audio/generate_lyria_bgm.mjs
 */

import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";

const API_KEY = process.env.GEMINI_API_KEY;
if (!API_KEY) {
  console.error("Missing GEMINI_API_KEY. Set GEMINI_API_KEY to generate BGM with Google Lyria RealTime.");
  console.error("Fallback: run `python3 tools/audio/generate_audio.py` for keyless local synthesis.");
  process.exit(1);
}

const { GoogleGenAI } = await import("@google/genai");
const ai = new GoogleGenAI({ apiKey: API_KEY, apiVersion: "v1alpha" });
const outDir = path.resolve("assets/audio");
fs.mkdirSync(outDir, { recursive: true });

async function generateTrack({ name, prompts, bpm, density, brightness, durationSec }) {
  const wantBytes = Math.floor(durationSec * 48000 * 2 * 2);
  const chunks = [];
  let gotBytes = 0;

  await new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error(`Timeout generating ${name}`)), (durationSec * 2.5 + 30) * 1000);
    ai.live.music
      .connect({
        model: "models/lyria-realtime-exp",
        callbacks: {
          onmessage: (msg) => {
            const audio = msg?.serverContent?.audioChunks;
            if (!audio) return;
            for (const c of audio) {
              const buf = Buffer.from(c.data, "base64");
              chunks.push(buf);
              gotBytes += buf.length;
            }
            if (gotBytes >= wantBytes) {
              clearTimeout(timer);
              resolve();
            }
          },
          onerror: (err) => {
            clearTimeout(timer);
            reject(err);
          },
        },
      })
      .then(async (session) => {
        await session.setWeightedPrompts({ weightedPrompts: prompts });
        await session.setMusicGenerationConfig({
          musicGenerationConfig: { bpm, density, brightness },
        });
        await session.play();
      })
      .catch((err) => {
        clearTimeout(timer);
        reject(err);
      });
  });

  if (gotBytes < wantBytes) {
    throw new Error(`Lyria quota exhausted or stream ended early for ${name} (${gotBytes}/${wantBytes} bytes)`);
  }

  const pcmPath = path.join(outDir, `${name}.pcm`);
  const wavPath = path.join(outDir, `${name}.wav`);
  fs.writeFileSync(pcmPath, Buffer.concat(chunks).subarray(0, wantBytes));
  execFileSync("ffmpeg", [
    "-y", "-loglevel", "error",
    "-f", "s16le", "-ar", "48000", "-ac", "2", "-i", pcmPath,
    "-ar", "44100", "-ac", "2", wavPath,
  ]);
  fs.unlinkSync(pcmPath);
  console.log(`Generated Google Lyria BGM: ${wavPath}`);
}

await generateTrack({
  name: "bgm_prep",
  prompts: [
    { text: "Chinese guzheng pentatonic melody", weight: 1.0 },
    { text: "celesta music box high register", weight: 0.7 },
    { text: "bamboo flute light airy pure instrumental", weight: 0.5 },
  ],
  bpm: 88,
  density: 0.52,
  brightness: 0.92,
  durationSec: 32,
});

await generateTrack({
  name: "bgm_combat",
  prompts: [
    { text: "Chinese pipa fast heroic melody", weight: 1.0 },
    { text: "bright orchestral strings fantasy battle", weight: 0.8 },
    { text: "crisp war percussion pure instrumental", weight: 0.6 },
  ],
  bpm: 124,
  density: 0.72,
  brightness: 0.90,
  durationSec: 32,
});
