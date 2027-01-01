"""Cargo target selection for the shared development queue."""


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
    "renderer": ["-p", "crystal-bevy", "--bin", "capture-map", "--features", "location-tester"],
    "battle-preview": ["-p", "crystal-bevy", "--example", "immersive_battle_3d",
                       "--features", "location-tester"],
}


def command(action, component):
    if component in ("game", "2d"):
        alias = "game-check" if action == "check" else "game"
        return ["cargo", alias + ("-2d" if component == "2d" else "")]
    if action == "build" and component in ("tui", "server"):
        return ["cargo", "terminal" if component == "tui" else "web-server"]
    return ["cargo", action, "--locked", *TARGETS[component]]


if __name__ == "__main__":
    import os
    from pathlib import Path
    import sys

    # Direct invocations use the same coordinator as the just recipes.
    os.execv(sys.executable, [sys.executable, "-B", str(Path(__file__).with_name("build_queue.py")),
                              *sys.argv[1:]])
