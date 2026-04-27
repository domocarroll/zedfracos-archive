"""ElevenLabs voice generation for video walkthroughs."""

import os
import json
import httpx
from pathlib import Path
from dataclasses import dataclass


@dataclass
class AudioClip:
    scene_id: str
    path: Path
    duration: float
    text: str


class VoiceGenerator:
    BASE_URL = "https://api.elevenlabs.io/v1"

    def __init__(self, api_key: str | None = None):
        self.api_key = api_key or os.environ.get("ELEVENLABS_API_KEY")
        if not self.api_key:
            raise ValueError("ELEVENLABS_API_KEY not set")

        self.client = httpx.Client(
            base_url=self.BASE_URL,
            headers={"xi-api-key": self.api_key},
            timeout=60.0
        )

    def generate_speech(
        self,
        text: str,
        voice_id: str,
        output_path: Path,
        stability: float = 0.5,
        similarity_boost: float = 0.75,
        style: float = 0.4,
    ) -> Path:
        """Generate speech audio from text."""
        response = self.client.post(
            f"/text-to-speech/{voice_id}",
            json={
                "text": text,
                "model_id": "eleven_multilingual_v2",
                "voice_settings": {
                    "stability": stability,
                    "similarity_boost": similarity_boost,
                    "style": style,
                }
            },
        )
        response.raise_for_status()

        output_path.parent.mkdir(parents=True, exist_ok=True)
        output_path.write_bytes(response.content)
        return output_path

    def get_audio_duration(self, audio_path: Path) -> float:
        """Get duration of audio file in seconds using ffprobe."""
        import subprocess
        result = subprocess.run(
            [
                "ffprobe", "-v", "quiet", "-show_entries",
                "format=duration", "-of", "csv=p=0", str(audio_path)
            ],
            capture_output=True,
            text=True,
        )
        return float(result.stdout.strip())

    def generate_all_scenes(
        self,
        script: dict,
        output_dir: Path,
    ) -> list[AudioClip]:
        """Generate audio for all scenes in a script."""
        output_dir.mkdir(parents=True, exist_ok=True)
        clips = []

        voice_id = script.get("voice_id", "Xb7hH8MSUJpSbSDYk0k2")
        voice_settings = script.get("voice_settings", {})

        for scene in script["scenes"]:
            scene_id = scene["id"]
            text = scene["voiceover"]
            output_path = output_dir / f"{scene_id}.mp3"

            print(f"Generating voice for: {scene_id}")
            self.generate_speech(
                text=text,
                voice_id=voice_id,
                output_path=output_path,
                **voice_settings,
            )

            duration = self.get_audio_duration(output_path)
            pause = scene.get("pause_after", 1.0)

            clips.append(AudioClip(
                scene_id=scene_id,
                path=output_path,
                duration=duration + pause,
                text=text,
            ))
            print(f"  -> {duration:.2f}s audio + {pause}s pause")

        return clips


def main():
    """Test voice generation."""
    import argparse
    parser = argparse.ArgumentParser()
    parser.add_argument("--script", type=Path, default=Path(__file__).parent / "script.json")
    parser.add_argument("--output", type=Path, default=Path(__file__).parent / "output/audio")
    args = parser.parse_args()

    with open(args.script) as f:
        script = json.load(f)

    generator = VoiceGenerator()
    clips = generator.generate_all_scenes(script, args.output)

    total_duration = sum(c.duration for c in clips)
    print(f"\nGenerated {len(clips)} clips, total duration: {total_duration:.1f}s")


if __name__ == "__main__":
    main()
