"""Verify the engine JPEG streams, rebuilt IJG codec and image conversion.

Run python scripts/frida/jpeg_codec.py on the Wine host. The game reads its
own first JPEG. All comparisons use copies, including the 770 extra cases.
The packed BGR24 frame and its dimensions are saved under build/verify.
"""

from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import image_probe


if __name__ == "__main__":
    image_probe.run(__file__, "CDSJpegImage", 3)
