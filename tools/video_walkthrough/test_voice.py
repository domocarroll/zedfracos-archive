#!/usr/bin/env python3
"""Test voice generation."""
import os
from pathlib import Path
from dotenv import load_dotenv

load_dotenv()

from voice import VoiceGenerator
import json

with open('script.json') as f:
    script = json.load(f)

gen = VoiceGenerator()
print('Testing voice generation with first scene...')
print(f'Text: "{script["scenes"][0]["voiceover"]}"')

Path('output').mkdir(exist_ok=True)
gen.generate_speech(
    text=script['scenes'][0]['voiceover'],
    voice_id=script['voice_id'],
    output_path=Path('output/test_voice.mp3'),
)
print('Success! Audio saved to output/test_voice.mp3')
