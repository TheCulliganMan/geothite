"""Install only the macOS 15.5 sysroot from Apple's Command Line Tools 16.4."""
import hashlib
import lzma
from pathlib import Path
import struct
import subprocess
import urllib.request


URL = ("https://swcdn.apple.com/content/downloads/52/01/082-41241-A_0747ZN8FHV/"
       "dectd075r63pppkkzsb75qk61s0lfee22j/CLTools_macOSNMOS_SDK.pkg")
SHA256 = "ba3453d62b3d2babf67f3a4a44e8073d6555c85f114856f4390a1f53bd76e24a"
SDK = "Library/Developer/CommandLineTools/SDKs/MacOSX15.5.sdk"


def unpack(payload, output):
    # The PBZX stream contains independently compressed chunks of a cpio archive.
    if payload[:4] != b"pbzx":
        raise ValueError("Unexpected SDK payload")
    offset = 12
    while offset < len(payload):
        size, length = struct.unpack_from(">QQ", payload, offset)
        offset += 16
        chunk = payload[offset:offset + length]
        offset += length
        if chunk.startswith(b"\xfd7zXZ\0"):
            chunk = lzma.decompress(chunk)
        if len(chunk) != size:
            raise ValueError("Incomplete SDK chunk")
        output.write(chunk)


with urllib.request.urlopen(URL, timeout=120) as response:
    package = response.read()
if hashlib.sha256(package).hexdigest() != SHA256:
    raise ValueError("Unexpected Apple SDK package")
payload = subprocess.check_output(["bsdtar", "-xOf", "-", "Payload"], input=package)
with Path("/tmp/sdk.cpio").open("wb") as archive:
    unpack(payload, archive)
subprocess.run(["bsdtar", "-xf", "/tmp/sdk.cpio", "-C", "/tmp", "./" + SDK], check=True)
Path("/tmp", SDK).rename("/opt/MacOSX15.5.sdk")
