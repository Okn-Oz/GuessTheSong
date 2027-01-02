import sys
from pathlib import Path

import torch
import demucs.api

BASE_DIR = Path(__file__).resolve().parent
SONGS_DIR = BASE_DIR / "songs"
OUTPUT_DIR = BASE_DIR / "separated"
INPUT_EXTENSIONS = {".mp3", ".wav", ".flac", ".m4a", ".ogg"}

separator = demucs.api.Separator(
    model="htdemucs_6s",
    device="cuda" if torch.cuda.is_available() else "cpu",
    progress=True,
)


def separate(file):
    file = Path(file)
    out_dir = OUTPUT_DIR / file.stem

    stems = [stem for stem in separator.model.sources if stem != "piano"]
    if all((out_dir / f"{stem}.mp3").exists() for stem in stems):
        print(f"Skipped (already separated): {file.name}")
        return

    _, separated = separator.separate_audio_file(file)
    separated["other"] += separated.pop("piano")

    out_dir.mkdir(parents=True, exist_ok=True)

    for stem, source in separated.items():
        out_file = out_dir / f"{stem}.mp3"
        demucs.api.save_audio(source, out_file, samplerate=separator.samplerate)
        print(f"Saved: {out_file.relative_to(BASE_DIR)}")


if __name__ == "__main__":
    SONGS_DIR.mkdir(parents=True, exist_ok=True)
    OUTPUT_DIR.mkdir(parents=True, exist_ok=True)
    songs = sorted(f for f in SONGS_DIR.iterdir() if f.suffix.lower() in INPUT_EXTENSIONS)
    failed = []

    if not songs:
        print(f"No songs found. Put your songs ({', '.join(sorted(INPUT_EXTENSIONS))}) in: {SONGS_DIR}")

    for i, song in enumerate(songs, 1):
        print(f"[{i}/{len(songs)}] {song.name}")
        try:
            separate(song)
        except Exception as err:
            print(f"ERROR: could not separate {song.name}: {err}")
            failed.append(song.name)

    if failed:
        print(f"\nFailed to separate {len(failed)} song(s): {', '.join(failed)}")
        sys.exit(1)
