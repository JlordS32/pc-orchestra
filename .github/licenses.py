import collections
import json
import pathlib
import subprocess

TARGETS = [
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
    "x86_64-unknown-linux-gnu",
    "aarch64-apple-darwin",
    "x86_64-apple-darwin",
]
MIT = pathlib.Path("LICENSE").read_text().split("\n\n", 2)[2]


def run(*command):
    return subprocess.check_output(command, text=True)


def shipped():
    found = set()
    for target in TARGETS:
        tree = run("cargo", "tree", "--locked", "-e", "normal", "--prefix", "none", "--target", target, "-f", "{p}")
        found |= {tuple(line.split()[:2]) for line in tree.splitlines() if line}
    return found


def text_of(package):
    folder = pathlib.Path(package["manifest_path"]).parent
    marks = ("LICEN", "COPYING", "NOTICE")
    files = sorted(file for file in folder.iterdir() if file.is_file() and any(mark in file.name.upper() for mark in marks))
    notices = [file for file in files if "NOTICE" in file.name.upper()]
    mit = [file for file in files if "MIT" in file.name.upper()]
    unicode = [file for file in files if "UNICODE" in file.name.upper()]
    chosen = (mit[:1] or files[:1]) + unicode + notices
    if chosen:
        return "\n\n".join(file.read_text(errors="replace").strip() for file in chosen)
    assert "MIT" in package["license"], package["name"]
    owners = ", ".join(package["authors"]) or f"The {package['name']} authors"
    return f"MIT License\n\nCopyright (c) {owners}\n\n{MIT.strip()}"


packages = json.loads(run("cargo", "metadata", "--format-version", "1", "--locked"))["packages"]
used = shipped()
groups = collections.defaultdict(list)
for package in packages:
    if (package["name"], "v" + package["version"]) in used and package["name"] != "pc-orchestra":
        groups[text_of(package)].append(f"{package['name']} {package['version']}")

groups[f"MIT License\n\nCopyright (c) The Rust Project contributors\n\n{MIT.strip()}"].append("Rust standard library")

rule = "=" * 80
parts = ["PC Orchestra is built with the open source packages below. Thank you to everyone who made them."]
parts += [f"{rule}\n{', '.join(sorted(names))}\n{rule}\n\n{text}" for text, names in sorted(groups.items(), key=lambda group: sorted(group[1]))]
pathlib.Path("assets/third-party-licenses.txt").write_text("\n\n".join(parts) + "\n")
