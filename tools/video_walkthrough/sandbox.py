"""E2B Desktop sandbox orchestration for screen recording demos."""

import os
import time
import base64
import httpx
import anthropic
from pathlib import Path
from dataclasses import dataclass


@dataclass
class Recording:
    scene_id: str
    path: Path
    duration: float


class DesktopSandbox:
    """E2B Desktop sandbox wrapper for SubfracOS demos."""

    def __init__(self, api_key: str | None = None):
        self.api_key = api_key or os.environ.get("E2B_API_KEY")
        if not self.api_key:
            raise ValueError("E2B_API_KEY not set")

        self.sandbox = None
        self.resolution = (1920, 1080)

    def start(self, template: str = "desktop"):
        """Start the desktop sandbox."""
        from e2b_desktop import Sandbox

        print("Starting E2B desktop sandbox...")
        self.sandbox = Sandbox.create(
            resolution=self.resolution,
            api_key=self.api_key,
        )
        print(f"Sandbox started")

        self._setup_environment()
        return self

    def _setup_environment(self):
        """Set up the demo environment."""
        print("Setting up demo environment...")

        self.sandbox.commands.run("mkdir -p /tmp/recordings /tmp/demo-project", timeout=30)

        self.sandbox.commands.run("""
            cat > /tmp/demo-project/main.py << 'EOF'
# Demo project main file
def main():
    \"\"\"Entry point for the application.\"\"\"
    print("Hello from SubfracOS!")

if __name__ == "__main__":
    main()
EOF
        """, timeout=30)

        self.sandbox.commands.run("""
            cat > /tmp/demo-project/config.json << 'EOF'
{
  "name": "demo-project",
  "version": "1.0.0",
  "description": "A sample project for the walkthrough"
}
EOF
        """, timeout=30)

    DEFAULT_BINARY_URL = "https://github.com/domocarroll/subfracOS/releases/download/subfracos-v0.1.0/subfracos-linux-x64.tar.gz"

    def install_subfracos(self, binary_url: str | None = None):
        """Install SubfracOS in the sandbox."""
        url = binary_url or self.DEFAULT_BINARY_URL
        print(f"Installing SubfracOS from {url}...")

        self.sandbox.commands.run(
            f'cd /tmp && curl -L "{url}" | tar xz && chmod +x subfracos',
            timeout=300,
        )

        print("SubfracOS installed")

    def launch_app(self):
        """Launch SubfracOS with the demo project."""
        print("Launching SubfracOS...")
        self.sandbox.commands.run(
            "subfracos /tmp/demo-project &",
            background=True
        )
        time.sleep(3)

    def start_recording(self, output_path: str) -> str:
        """Start screen recording."""
        self.sandbox.commands.run(f"""
            ffmpeg -video_size {self.resolution[0]}x{self.resolution[1]} \
                -framerate 30 -f x11grab -i :0.0 \
                -c:v libx264 -preset ultrafast -crf 23 \
                -y {output_path} &
            echo $! > /tmp/ffmpeg.pid
        """, background=True)
        time.sleep(0.5)
        return output_path

    def stop_recording(self) -> None:
        """Stop the current recording."""
        self.sandbox.commands.run("kill $(cat /tmp/ffmpeg.pid) 2>/dev/null || true")
        time.sleep(1)

    def screenshot(self) -> bytes:
        """Capture current screen as PNG bytes."""
        return self.sandbox.screenshot()

    def screenshot_base64(self) -> str:
        """Capture current screen as base64."""
        return base64.b64encode(self.screenshot()).decode()

    def execute_action(self, action: dict):
        """Execute a single action."""
        action_type = action["type"]

        if action_type == "wait":
            time.sleep(action["duration"] / 1000)

        elif action_type == "click":
            x, y = self._find_target(action.get("target"))
            self.sandbox.left_click(x, y)

        elif action_type == "right_click":
            x, y = self._find_target(action.get("target"))
            self.sandbox.right_click(x, y)

        elif action_type == "type":
            self.sandbox.write(action["text"])

        elif action_type == "press":
            self.sandbox.press(action["key"])

        elif action_type == "hotkey":
            keys = action["keys"]
            key_sequence = "+".join(keys)
            self.sandbox.press(key_sequence)

    def _find_target(self, target: str | None) -> tuple[int, int]:
        """Find target coordinates using computer vision or defaults."""
        if target is None:
            return (self.resolution[0] // 2, self.resolution[1] // 2)

        defaults = {
            "sidebar_file": (150, 200),
            "file_dialog": (500, 400),
            "avatar": (self.resolution[0] - 50, 30),
            "agent_panel": (self.resolution[0] - 200, 400),
        }

        if target in defaults:
            return defaults[target]

        return self._find_with_vision(target)

    def _find_with_vision(self, target: str) -> tuple[int, int]:
        """Use Claude computer use to find a target element."""
        client = anthropic.Anthropic()
        screenshot = self.screenshot_base64()

        response = client.messages.create(
            model="claude-sonnet-4-20250514",
            max_tokens=256,
            messages=[{
                "role": "user",
                "content": [
                    {
                        "type": "image",
                        "source": {
                            "type": "base64",
                            "media_type": "image/png",
                            "data": screenshot
                        }
                    },
                    {
                        "type": "text",
                        "text": f"Find the {target} element and return its center coordinates as JSON: {{\"x\": number, \"y\": number}}. Only return the JSON, nothing else."
                    }
                ]
            }]
        )

        import json
        coords = json.loads(response.content[0].text)
        return (coords["x"], coords["y"])

    def download_file(self, remote_path: str, local_path: Path):
        """Download a file from the sandbox."""
        local_path.parent.mkdir(parents=True, exist_ok=True)

        url = self.sandbox.download_url(remote_path)
        response = httpx.get(url, timeout=60)
        response.raise_for_status()
        local_path.write_bytes(response.content)

    def close(self):
        """Shut down the sandbox."""
        if self.sandbox:
            self.sandbox.kill()
            self.sandbox = None


class SceneRecorder:
    """Records individual scenes with proper timing."""

    def __init__(self, sandbox: DesktopSandbox):
        self.sandbox = sandbox

    def record_scene(
        self,
        scene: dict,
        target_duration: float,
        output_path: Path,
    ) -> Recording:
        """Record a single scene, pacing actions to match audio duration."""
        scene_id = scene["id"]
        actions = scene.get("actions", [])

        total_wait = sum(
            a.get("duration", 500) for a in actions if a["type"] == "wait"
        ) / 1000

        action_count = len([a for a in actions if a["type"] != "wait"])
        action_time = action_count * 0.3

        scripted_duration = total_wait + action_time
        padding = max(0, target_duration - scripted_duration)
        per_action_padding = padding / max(action_count, 1)

        remote_path = f"/tmp/recordings/{scene_id}.mp4"
        print(f"Recording scene: {scene_id} (target: {target_duration:.1f}s)")

        self.sandbox.start_recording(remote_path)
        time.sleep(0.5)

        for action in actions:
            self.sandbox.execute_action(action)
            if action["type"] != "wait":
                time.sleep(per_action_padding)

        time.sleep(scene.get("pause_after", 1.0))

        self.sandbox.stop_recording()
        time.sleep(0.5)

        self.sandbox.download_file(remote_path, output_path)

        return Recording(
            scene_id=scene_id,
            path=output_path,
            duration=target_duration,
        )


def main():
    """Test sandbox functionality."""
    sandbox = DesktopSandbox()

    try:
        sandbox.start()
        sandbox.install_subfracos()
        sandbox.launch_app()

        time.sleep(2)

        screenshot = sandbox.screenshot()
        Path("test_screenshot.png").write_bytes(screenshot)
        print("Screenshot saved to test_screenshot.png")

    finally:
        sandbox.close()


if __name__ == "__main__":
    main()
