"""Rattles, bat wings, mole and crayfish claws, vocal sacs and shells."""

VIEWS = {
    "Hushiss": (62, 7, -145, 9),
    "Castanake": (60, 6, -151, 8),
    "Hushbat": (40, 8, -139, 9),
    "Deepulse": (19, 6, -154, 8),
    "Noctector": (14, 5, -155, 7),
    "Tactunnel": (33, 19, -116, 9),
    "Clinklaw": (47, 23, -147, 20),
    "Trapnack": (52, 22, -146, 21),
    "Chorip": (35, 7, -125, 11),
    "Choirbog": (26, 8, -132, 10),
    "Snugslug": (53, 10, -112, 14),
    "Mantlsnail": (56, 7, -112, 12),
    "Cloisterra": (54, 6, -119, 12),
}


def carve(m):
    name = m.name
    if name == "Hushiss":
        m.join("Link", (1.18, 1.12, 1.15), "floor")
        m.shape("Brow", (1.07, 1.15, 1.07))
        m.tint("Crest and belly|Skull|Link", "dedacf", .80, "bebeae")
    elif name == "Castanake":
        m.join("Clapper|Keratin shell", (1.15, 1.08, 1.09), "floor")
        m.shape("Fang", (1.15, 1.18, 1.12), "top")
        m.tint("Crest and belly|Skull|Keratin shell", "efa04c", .70, "e99844")
        m.tint("Keratin shell|Crest and belly", "48283e", .7, "69414a")
    elif name in {"Hushbat", "Deepulse", "Noctector"}:
        wing = "Membrane|Finger|Arm web|Leading edge|Lantern sheen|Thumb"
        if name == "Hushbat":
            m.shape("Ear", (.77, .90, .92), "floor")
            m.pair(wing, (1.14, .85, 1.09), "floor")
            m.tint("Skull|Bib|Ear", "c987fc", .72, "ad60e3")
            m.tint("Membrane|Shawl", "6232b0", .65, "472c89")
        elif name == "Deepulse":
            m.join(wing, (1.08, 1.04, 1.09), "floor")
            m.pair("Pad|Claw|Toe|Ankle", (1.10, 1.14, 1.10), "floor")
            m.shape("Ear", (.83, 1.08, 1.04), "floor")
            m.tint("Skull|Lock|Winter ruff", "ea51df", .68, "b95cbd", .46)
        else:
            m.join(wing, (1.06, 1., 1.16), "floor")
            m.sweep(wing, 1, .55, .15, (0., -.065, .033))
            m.shape("Tail", (1.18, 1.13, 1.13), "floor")
            m.shape("Ear", (.86, 1.15, 1.03), "floor")
            m.tint("Skull|Lock|Winter ruff", "5234ac", .57, "3546a8")
    elif name == "Tactunnel":
        # Separate the nose from the nearer shovel in the oblique view.
        m.join("Disk|Sensory lobe|Nose", (.88, .89, .89), move=(0., -.034, .019))
        m.shape("Claw", (1.17, 1.21, 1.08), "floor")
        m.pair("Digger|Knuckle|Claw", (.96, 1.09, 1.09), "floor")
        m.sweep("Tail", 0, .20, .65, (0., .07, .055))
        m.tint("Digger|Muzzle|Mole", "6739bb", .68, "8657d1")
    elif name in {"Clinklaw", "Trapnack"}:
        # Pincers hang down beside the walking legs. Keep both halves
        # and the rivet on a common arc from the elbow to the cutter tip.
        chela = "Arm|Elbow|Palm|Pivot|Shell pin|Crusher|Cutter"
        m.sweep(chela, 2, .28, 1., (0., -.15, -.09))
        m.pair("Stem|Orb|Eye|Pupil|Catchlight", (1.11, 1.12, 1.11), "floor")
        m.shape("Joint|Hook", (1.11, 1.16, 1.13), "floor")
        if name == "Clinklaw":
            m.shape("Mantle", (1.07, 1.13, 1.06), "floor")
            m.tint("Crusher|Palm|Mantle", "c39261", .82, "c79664")
        else:
            m.join("Hoop|Tie|Latch|Carapace", (1.06, 1.17, 1.06), "floor")
            m.tint("Hoop|Crusher|Palm", "94b8ab", .64, "a2c3b7")
    elif name in {"Chorip", "Choirbog"}:
        m.pair("Foot|Digit|Toe pad|Webbing", (1.15, 1.09, 1.15), "floor")
        if name == "Chorip":
            m.join("Vocal sac|Wet shine", (1.07, 1.10, 1.10), "top")
            m.shape("Flute", (1.05, 1.06, 1.10))
            m.tint("Body|Face|Haunch", "293d8f", .75, "485484")
        else:
            m.shape("Haunch", (1.12, 1.12, 1.09), "floor")
            m.join("Vocal sac|Wet shine", (1.07, 1.15, 1.08), "top")
            m.shape("Drowsy lid", (1.02, .91, 1.04), "top")
            m.tint("Vocal sac", "cc83e7", .64, "c58ad9")
    else:
        snail(m)


def snail(m):
    # Duck the face into the opening and extend the lip over it. Move
    # the full eyestalk assembly with the neck so the gaze still travels.
    head = "Neck|Face|Smile|Tentacle|Eye|Ring|White|Pupil|Dot"
    m.shape("Lip foot", (1.10, 1.15, 1.09), "floor")
    if m.name == "Cloisterra":
        m.sweep("Hood|Shade|Scroll|Mantle", 2, .12, .53, (0., -.058, .093))
        m.shape("Frond", (1.22, 1.1, 1.19), "floor")
        m.shape("Ruffle|Mantle folds", (1.09, 1.11, 1.11), "floor")
        m.tint("Hood|Mantle|Scroll|Frond", "f346ad", .7, "f769b1")
        return
    m.sweep(head, 1, .09, .56, (0., -.109, -.044))
    m.sweep("Mantle|Spire", 2, -.10, .31, (0., -.082, .083))
    m.shape("Shell", (1.05, 1.03, 1.03), "floor")
    if m.name == "Snugslug":
        m.tint("Shell|Spire", "791eb3", .64, "8135ae")
        m.tint(head, "ff866f", .53, "ff816e")
    else:
        m.shape("Ruffle|Mantle folds", (1.06, 1.19, 1.09), "floor")
        m.tint("Spire|Mantle|Mantle folds", "ff5597", .78, "ff6c89")
