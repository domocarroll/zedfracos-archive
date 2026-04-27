#!/usr/bin/env python3
"""
Autonomous Video Walkthrough Generator

Generates a complete video walkthrough by:
1. Generating voiceovers with ElevenLabs
2. Recording screen demos in E2B sandbox
3. Assembling final video with FFmpeg
"""

import json
import argparse
from pathlib import Path
from dataclasses import dataclass
from dotenv import load_dotenv

load_dotenv()

from voice import VoiceGenerator, AudioClip
from sandbox import DesktopSandbox, SceneRecorder, Recording
from video import VideoAssembler, VideoSegment


@dataclass
class WalkthroughConfig:
    script_path: Path
    output_dir: Path
    subfracos_binary: str | None = None
    skip_voice: bool = False
    skip_recording: bool = False
    skip_assembly: bool = False


def load_script(path: Path) -> dict:
    """Load and validate the script JSON."""
    with open(path) as f:
        script = json.load(f)

    required = ["title", "scenes"]
    for key in required:
        if key not in script:
            raise ValueError(f"Script missing required key: {key}")

    for scene in script["scenes"]:
        if "id" not in scene or "voiceover" not in scene:
            raise ValueError(f"Scene missing id or voiceover: {scene}")

    return script


def generate_voiceovers(script: dict, output_dir: Path) -> list[AudioClip]:
    """Generate all voiceover audio clips."""
    print("\n=== PHASE 1: Generating Voiceovers ===\n")

    generator = VoiceGenerator()
    audio_dir = output_dir / "audio"
    clips = generator.generate_all_scenes(script, audio_dir)

    total = sum(c.duration for c in clips)
    print(f"\nGenerated {len(clips)} clips, total: {total:.1f}s")

    return clips


def record_screens(
    script: dict,
    audio_clips: list[AudioClip],
    output_dir: Path,
    binary_url: str | None = None,
) -> list[Recording]:
    """Record all screen demos in sandbox."""
    print("\n=== PHASE 2: Recording Screen Demos ===\n")

    sandbox = DesktopSandbox()
    recordings = []

    try:
        sandbox.start()

        if binary_url:
            sandbox.install_subfracos(binary_url)
        else:
            sandbox.install_subfracos()

        sandbox.launch_app()

        recorder = SceneRecorder(sandbox)
        video_dir = output_dir / "video"
        video_dir.mkdir(parents=True, exist_ok=True)

        audio_by_id = {c.scene_id: c for c in audio_clips}

        for scene in script["scenes"]:
            scene_id = scene["id"]
            audio = audio_by_id.get(scene_id)
            if not audio:
                print(f"Warning: No audio for scene {scene_id}, skipping")
                continue

            output_path = video_dir / f"{scene_id}.mp4"
            recording = recorder.record_scene(
                scene=scene,
                target_duration=audio.duration,
                output_path=output_path,
            )
            recordings.append(recording)

    finally:
        sandbox.close()

    print(f"\nRecorded {len(recordings)} scenes")
    return recordings


def assemble_video(
    script: dict,
    audio_clips: list[AudioClip],
    recordings: list[Recording],
    output_dir: Path,
) -> Path:
    """Assemble final video from components."""
    print("\n=== PHASE 3: Assembling Video ===\n")

    assembler = VideoAssembler(output_dir)

    audio_by_id = {c.scene_id: c for c in audio_clips}
    video_by_id = {r.scene_id: r for r in recordings}

    segments = []
    for scene in script["scenes"]:
        scene_id = scene["id"]
        audio = audio_by_id.get(scene_id)
        video = video_by_id.get(scene_id)

        if not audio or not video:
            print(f"Warning: Missing components for {scene_id}, skipping")
            continue

        segments.append(VideoSegment(
            scene_id=scene_id,
            video_path=video.path,
            audio_path=audio.path,
            duration=audio.duration,
        ))

    title_slug = script["title"].lower().replace(" ", "_")
    output_path = output_dir / f"{title_slug}.mp4"

    return assembler.assemble_walkthrough(segments, script, output_path)


def create_walkthrough(config: WalkthroughConfig) -> Path:
    """Main orchestration function."""
    print(f"Creating walkthrough from: {config.script_path}")
    print(f"Output directory: {config.output_dir}")

    config.output_dir.mkdir(parents=True, exist_ok=True)

    script = load_script(config.script_path)
    print(f"Loaded script: {script['title']} ({len(script['scenes'])} scenes)")

    if config.skip_voice:
        audio_dir = config.output_dir / "audio"
        audio_clips = [
            AudioClip(
                scene_id=s["id"],
                path=audio_dir / f"{s['id']}.mp3",
                duration=5.0,
                text=s["voiceover"],
            )
            for s in script["scenes"]
        ]
    else:
        audio_clips = generate_voiceovers(script, config.output_dir)

    if config.skip_recording:
        video_dir = config.output_dir / "video"
        recordings = [
            Recording(
                scene_id=s["id"],
                path=video_dir / f"{s['id']}.mp4",
                duration=5.0,
            )
            for s in script["scenes"]
        ]
    else:
        recordings = record_screens(
            script, audio_clips, config.output_dir, config.subfracos_binary
        )

    if config.skip_assembly:
        print("\nSkipping assembly (--skip-assembly)")
        return config.output_dir / "walkthrough.mp4"

    final_video = assemble_video(script, audio_clips, recordings, config.output_dir)

    print(f"\n=== COMPLETE ===")
    print(f"Final video: {final_video}")

    return final_video


def main():
    parser = argparse.ArgumentParser(
        description="Generate autonomous video walkthroughs"
    )
    parser.add_argument(
        "--script",
        type=Path,
        default=Path(__file__).parent / "script.json",
        help="Path to script JSON file",
    )
    parser.add_argument(
        "--output",
        type=Path,
        default=Path(__file__).parent / "output",
        help="Output directory for generated files",
    )
    parser.add_argument(
        "--binary",
        type=str,
        default=None,
        help="URL to SubfracOS binary tarball",
    )
    parser.add_argument(
        "--skip-voice",
        action="store_true",
        help="Skip voice generation (use existing audio)",
    )
    parser.add_argument(
        "--skip-recording",
        action="store_true",
        help="Skip screen recording (use existing video)",
    )
    parser.add_argument(
        "--skip-assembly",
        action="store_true",
        help="Skip final assembly",
    )
    parser.add_argument(
        "--voice-only",
        action="store_true",
        help="Only generate voiceovers",
    )

    args = parser.parse_args()

    if args.voice_only:
        script = load_script(args.script)
        generate_voiceovers(script, args.output)
        return

    config = WalkthroughConfig(
        script_path=args.script,
        output_dir=args.output,
        subfracos_binary=args.binary,
        skip_voice=args.skip_voice,
        skip_recording=args.skip_recording,
        skip_assembly=args.skip_assembly,
    )

    create_walkthrough(config)


if __name__ == "__main__":
    main()
