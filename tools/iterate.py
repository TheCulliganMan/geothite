"""Select one package target for a fast edit cycle using the normal dev cache."""

import argparse
import subprocess


# Only runtime assets are linked into clients. Keep their feature set stable
# when moving between the loader, runtime and game during one edit session.
TARGETS = {
    "core": ["-p", "crystal-core", "--lib"],
    "runtime": ["-p", "crystal-runtime", "--lib"],
    "net": ["-p", "crystal-net", "--lib"],
    "audio": ["-p", "crystal-audio", "--lib"],
    "assets": ["-p", "crystal-assets", "--lib", "--no-default-features"],
    "authoring": ["-p", "crystal-assets", "--lib"],
    "voxel": ["-p", "crystal-voxel-view", "--lib"],
    "tui": ["-p", "geothite", "--bin", "geothite"],
    "server": ["-p", "crystal-web-server", "--bin", "crystal-web-server"],
}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["check", "build"])
    parser.add_argument("component", choices=["game", "2d", *TARGETS])
    args, flags = parser.parse_known_args()
    if args.component in ("game", "2d"):
        alias = "game-check" if args.action == "check" else "game"
        command = [alias + ("-2d" if args.component == "2d" else "")]
    elif args.action == "build" and args.component in ("tui", "server"):
        command = ["terminal" if args.component == "tui" else "web-server"]
    else:
        command = [args.action, "--locked", *TARGETS[args.component]]
    raise SystemExit(subprocess.call(["cargo", *command, *flags]))


if __name__ == "__main__":
    main()
