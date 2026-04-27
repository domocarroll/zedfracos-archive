"""FFmpeg video assembly for walkthrough videos."""

import subprocess
import tempfile
from pathlib import Path
from dataclasses import dataclass


@dataclass
class VideoSegment:
    scene_id: str
    video_path: Path
    audio_path: Path
    duration: float


class VideoAssembler:
    """Assembles video segments with audio into final video."""

    def __init__(self, output_dir: Path):
        self.output_dir = output_dir
        self.output_dir.mkdir(parents=True, exist_ok=True)

    def _run_ffmpeg(self, args: list[str], check: bool = True):
        """Run ffmpeg command."""
        cmd = ["ffmpeg", "-y", "-hide_banner", "-loglevel", "warning"] + args
        print(f"Running: {' '.join(cmd[:10])}...")
        result = subprocess.run(cmd, capture_output=True, text=True)
        if check and result.returncode != 0:
            raise RuntimeError(f"FFmpeg failed: {result.stderr}")
        return result

    def trim_video(self, video_path: Path, duration: float, output_path: Path) -> Path:
        """Trim video to exact duration."""
        self._run_ffmpeg([
            "-i", str(video_path),
            "-t", str(duration),
            "-c:v", "libx264",
            "-preset", "fast",
            "-crf", "23",
            "-an",
            str(output_path),
        ])
        return output_path

    def combine_audio_video(
        self,
        video_path: Path,
        audio_path: Path,
        output_path: Path,
    ) -> Path:
        """Combine video with audio track."""
        self._run_ffmpeg([
            "-i", str(video_path),
            "-i", str(audio_path),
            "-c:v", "copy",
            "-c:a", "aac",
            "-b:a", "192k",
            "-map", "0:v:0",
            "-map", "1:a:0",
            "-shortest",
            str(output_path),
        ])
        return output_path

    def add_text_overlay(
        self,
        video_path: Path,
        text: str,
        output_path: Path,
        position: tuple[int, int] = (50, 50),
        font_size: int = 28,
        show_duration: tuple[float, float] = (1.0, 4.0),
    ) -> Path:
        """Add text overlay to video."""
        x, y = position
        start, end = show_duration

        filter_str = (
            f"drawtext=text='{text}':"
            f"fontsize={font_size}:"
            f"fontcolor=white:"
            f"borderw=2:"
            f"bordercolor=black:"
            f"x={x}:y={y}:"
            f"enable='between(t,{start},{end})'"
        )

        self._run_ffmpeg([
            "-i", str(video_path),
            "-vf", filter_str,
            "-c:v", "libx264",
            "-preset", "fast",
            "-crf", "23",
            "-c:a", "copy",
            str(output_path),
        ])
        return output_path

    def add_keyboard_shortcut_overlay(
        self,
        video_path: Path,
        shortcut: str,
        output_path: Path,
    ) -> Path:
        """Add keyboard shortcut callout to video (1080p assumed)."""
        filter_str = (
            f"drawbox=x=30:y=1000:w=200:h=50:color=black@0.7:t=fill,"
            f"drawtext=text='{shortcut}':"
            f"fontsize=24:"
            f"fontcolor=white:"
            f"x=50:y=1015"
        )

        self._run_ffmpeg([
            "-i", str(video_path),
            "-vf", filter_str,
            "-c:v", "libx264",
            "-preset", "fast",
            "-crf", "23",
            "-c:a", "copy",
            str(output_path),
        ])
        return output_path

    def concatenate(self, video_paths: list[Path], output_path: Path) -> Path:
        """Concatenate multiple videos into one."""
        with tempfile.NamedTemporaryFile(mode='w', suffix='.txt', delete=False) as f:
            for path in video_paths:
                f.write(f"file '{path.absolute()}'\n")
            filelist = f.name

        self._run_ffmpeg([
            "-f", "concat",
            "-safe", "0",
            "-i", filelist,
            "-c:v", "libx264",
            "-preset", "medium",
            "-crf", "22",
            "-c:a", "aac",
            "-b:a", "192k",
            str(output_path),
        ])

        Path(filelist).unlink()
        return output_path

    def add_intro_fade(self, video_path: Path, output_path: Path, duration: float = 1.0) -> Path:
        """Add fade-in effect to video."""
        self._run_ffmpeg([
            "-i", str(video_path),
            "-vf", f"fade=t=in:st=0:d={duration}",
            "-af", f"afade=t=in:st=0:d={duration}",
            "-c:v", "libx264",
            "-preset", "fast",
            "-crf", "23",
            str(output_path),
        ])
        return output_path

    def add_outro_fade(self, video_path: Path, output_path: Path, duration: float = 1.0) -> Path:
        """Add fade-out effect to video."""
        probe = subprocess.run(
            ["ffprobe", "-v", "quiet", "-show_entries", "format=duration",
             "-of", "csv=p=0", str(video_path)],
            capture_output=True, text=True
        )
        video_duration = float(probe.stdout.strip())
        fade_start = video_duration - duration

        self._run_ffmpeg([
            "-i", str(video_path),
            "-vf", f"fade=t=out:st={fade_start}:d={duration}",
            "-af", f"afade=t=out:st={fade_start}:d={duration}",
            "-c:v", "libx264",
            "-preset", "fast",
            "-crf", "23",
            str(output_path),
        ])
        return output_path

    def process_scene(
        self,
        segment: VideoSegment,
        keyboard_shortcut: str | None = None,
    ) -> Path:
        """Process a single scene: trim, combine audio, add overlays."""
        scene_dir = self.output_dir / "scenes"
        scene_dir.mkdir(exist_ok=True)

        trimmed = scene_dir / f"{segment.scene_id}_trimmed.mp4"
        self.trim_video(segment.video_path, segment.duration, trimmed)

        combined = scene_dir / f"{segment.scene_id}_combined.mp4"
        self.combine_audio_video(trimmed, segment.audio_path, combined)

        if keyboard_shortcut:
            final = scene_dir / f"{segment.scene_id}_final.mp4"
            self.add_keyboard_shortcut_overlay(combined, keyboard_shortcut, final)
            return final

        return combined

    def assemble_walkthrough(
        self,
        segments: list[VideoSegment],
        script: dict,
        output_path: Path,
    ) -> Path:
        """Assemble complete walkthrough video."""
        print(f"Assembling {len(segments)} segments...")

        shortcuts = {
            "quick_open": "Ctrl+P",
            "command_palette": "Ctrl+Shift+P",
            "split_view": "Ctrl+\\",
            "search": "Ctrl+Shift+F",
            "agent_intro": "Ctrl+Shift+A",
        }

        processed = []
        for segment in segments:
            shortcut = shortcuts.get(segment.scene_id)
            processed_path = self.process_scene(segment, shortcut)
            processed.append(processed_path)

        raw_output = self.output_dir / "raw_combined.mp4"
        self.concatenate(processed, raw_output)

        with_intro = self.output_dir / "with_intro.mp4"
        self.add_intro_fade(raw_output, with_intro)

        self.add_outro_fade(with_intro, output_path)

        print(f"Final video: {output_path}")
        return output_path


def main():
    """Test video assembly."""
    assembler = VideoAssembler(Path("output"))

    print("VideoAssembler ready")
    print("Use assemble_walkthrough() to combine segments")


if __name__ == "__main__":
    main()
