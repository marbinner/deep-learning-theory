---
type: definition
kind: object
summary: A slow point of a continuous-time dynamical system whose linearized transverse directions all contract, funneling nearby trajectories along a one-dimensional bottleneck.
source: "[[dinc2026ghost]]"
locator: "Section II.1, Definition (Ghost) and Assumption (Transverse stability at a slow point)"
review: draft
uses: ["[[Slow point]]"]
---

A **ghost point** is a [[Slow point]] of a continuous-time dynamical system whose linearized dynamics contract every direction transverse to the flow at that point. Nearby trajectories are therefore rapidly drawn onto a one-dimensional path through the slow point and linger there before escaping ([[dinc2026ghost]], Section II.1).

```quote
A ghost is a slow point $\boldsymbol{x}^{*}$ that satisfies the transverse stability assumption.
```

## Remarks

- The source names the transverse stability condition in the assumption just before this definition: for every direction in the orthogonal complement of the flow direction, the real part of the corresponding Jacobian eigenvalue is negative (Section II.1, Eq. (6)).
- In one dimension a ghost is the remnant of a saddle-node bifurcation that slows trajectories near its former location (Section II.1 and II.3).
