"""Python startup probe for the T30 harness. Not a CSV aggregation.

Writes through sys.stdout.buffer so Windows text-mode newline translation
cannot turn the single LF into CRLF (the LFZ print transport is LF-only).
"""
import argparse  # noqa: F401  (part of reference.py startup cost)
import csv  # noqa: F401
import json  # noqa: F401
import re  # noqa: F401
import sys
from pathlib import Path  # noqa: F401

sys.stdout.buffer.write(b"\n")
