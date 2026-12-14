.pragma library

function touch(e) {
    if (e.phase !== undefined && e.phase !== 0)
        return true;
    return false;
}

function delta(e, horizontal) {
    if (horizontal)
        return { angle: e.angleDelta.x !== 0 ? e.angleDelta.x : e.angleDelta.y, pixel: e.pixelDelta.x !== 0 ? e.pixelDelta.x : e.pixelDelta.y };
    return { angle: e.angleDelta.y, pixel: e.pixelDelta.y };
}
