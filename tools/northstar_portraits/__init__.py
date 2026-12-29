"""Final sculpt and portrait cameras for the in-game Minnesota skins."""

from . import (
    driftless,
    first_routes,
    grassland,
    headwaters,
    iron_range,
    lake_country,
    midway,
    north_shore,
    north_woods,
    partners,
    prairie,
    river_valley,
    shallows,
    towns,
    winter,
)
from .form import Form


# Keep the volumes in regional Pokédex order.
VOLUMES = (
    partners,
    first_routes,
    driftless,
    prairie,
    grassland,
    river_valley,
    shallows,
    towns,
    midway,
    lake_country,
    north_woods,
    iron_range,
    north_shore,
    winter,
    headwaters,
)


def sculpt(name, points, normals, colors, sections):
    """Finish the real-time mesh and return its front and reverse camera angles."""
    model = Form(name, points, normals, colors, sections)
    for volume in VOLUMES:
        if name in volume.VIEWS:
            volume.carve(model)
            front, elevation, back, rise = volume.VIEWS[name]
            return [[front, elevation], [back, rise]]
    raise ValueError(f"Missing Minnesota portrait for {name}")
