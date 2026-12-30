import argparse
from pathlib import Path
import subprocess
import sys


HERE = Path(__file__).resolve().parent
CLIENT = HERE.parents[3] / "openrl/tools/biome-gen/nb3_client.py"
REFERENCES = {
    "face": HERE / "reference/face.png",
    "front": HERE / "reference/front.png",
    "art": HERE.parents[1] / "assets/images/intro_splash.jpg"
}
TURN = (
    "Production four-view orthographic turnaround reference of ONE original pillow warrior from "
    "the attached small classic Czech game sprites. Reconstruct the model exactly in the same "
    "smooth, clean, simple late-1990s pre-rendered 3D cartoon language (NOT pixels, NO gradients "
    "on background). Preserve the squinting white eyes with tiny black pupils in two very dark "
    "recessed triangular slits, enormous angry folded brow made from the pillow itself, wide "
    "forehead tapering toward the eyes, tiny mischievous asymmetric smirk, long protruding round "
    "pinkish cloth nose, white boxing mitten fists with cuffs. It is just ONE plump square "
    "upright sewn cushion, slightly pinched at waist, off-white ivory cloth with warm soft "
    "shading; face on the front of the pillow at mid-height. The two upper corners of the pillow "
    "are pointy and stick out like little ears, a subtle rolled stitched seam between them, two "
    "small white shirt buttons on that seam. The two lower corners splay slightly sideways as "
    "tiny feet. NO legs, NO arms sticking out of the side, just two fists at hip height, each "
    "one touching the body, visible in profile. No separate head, clothes, weapon, gun, "
    "accessories or platform. Consistent clean early 3D, soft studio shading, no black outline, "
    "details must read when reduced to 48px." "\n"
    "STRICT fixed square grid with FOUR equal square cells exactly 2 columns, 2 rows, absolutely "
    "plain pure white #ffffff background, no cast shadows. TOP LEFT exact symmetrical front view "
    "(looks at camera), TOP RIGHT strict full profile nose points viewer LEFT, BOTTOM LEFT plain "
    "back view looking away, BOTTOM RIGHT strict full profile nose points viewer RIGHT. Every "
    "figure has identical standing pose, scale, texture, dimensions, and lighting, viewed at eye "
    "level, no perspective, centered in its own quadrant, from ear corners to feet filling 80 "
    "percent of cell height. All four figures fully visible, zero overlaps, no text, captions, "
    "labels or borders. Use first close-up as main face reference. The second reference shows "
    "front and ear buttons seen from ABOVE while carrying a weapon; remove the weapon and face "
    "front. Last is the original ad silhouette. No letters."
)
REGISTER = (
    "Transform the input reference sheet in place into a registered 3D game texture pass for "
    "machine use. Output the exact same 1024×1024 four-view 2×2 square arrangement supplied, all "
    "silhouettes and details pixel-perfectly aligned with their coordinates in the source. Keep "
    "every view in its original quadrant with precisely unchanged standing pose, scale, camera "
    "angles, position, dimensions, and proportions. No text grids borders or labels. "
)
PARTS = (
    "SEGMENTATION COLOURS EXACT. Background pure BLACK. All of the pillow's cloth including feet "
    "and corners pure RED (#ff0000). Two white boxing glove fists including cuffs pure GREEN "
    "(#00ff00). Both buttons centered on the seam on top pure BLUE (#0000ff). The projecting "
    "peach nose pure MAGENTA (#ff00ff). Both eyes including black recesses, iris and sclera CYAN "
    "(#00ffff). Mouth slit WHITE. All remaining cloth must be solid RED including every fold "
    "crease brow and seam. Anti-alias only at boundaries. No shading or gradients. A completely "
    "flat graphics semantic mask for machine use."
)
DEPTH = (
    "One linear normalized depth map image, GRAYSCALE. Black background (#000000). White is "
    "closest to the camera. Dark grey (25% white) at farthest visible parts of body, lighter "
    "greys (70%-85% white) at the nearest bulging surfaces and brightest white at the very tip "
    "of the nose and fists viewed from front. Preserve natural pillow curvature, recessed eyes "
    "and folds. NO contours, black lines, color, albedo, shadows, light sources or shading. "
    "Treat each view as a separate projection with its own depth."
)


def generate(client, dest, kind, prompt, references, preview):
    output = dest / (kind + ".png")
    args = [
        sys.executable, "-B", str(client), "--mode", "grounded", "--provider", "google",
        "--model", "nb3", "--size", "1K", "--aspect", "square", "--thinking", "high",
        "--max-retries", "0", "--prompt", prompt, "--output", str(output)
    ]
    for label, src in references.items():
        args.extend(("--ref", f"{label}={src.resolve(strict=True)}"))
    if preview:
        args.append("--show-prompt")
    elif output.exists():
        raise FileExistsError(output)
    subprocess.run(args, check=True)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("stage", choices=("turn", "parts", "depth"))
    parser.add_argument("output", type=Path)
    parser.add_argument("--client", type=Path, default=CLIENT)
    parser.add_argument("--preview", action="store_true")
    args = parser.parse_args()
    args.output.mkdir(exist_ok=True, parents=True)
    if args.stage == "turn":
        generate(args.client, args.output, "turn", TURN, REFERENCES, args.preview)
    else:
        mask = PARTS if args.stage == "parts" else DEPTH
        guide = {"reference": args.output / "turn.png"}
        generate(args.client, args.output, args.stage, REGISTER + mask, guide, args.preview)


if __name__ == "__main__":
    main()
