---
type: paper
title: "Detecting strange attractors in turbulence"
authors: [Floris Takens]
year: 1981
venue: "Dynamical Systems and Turbulence, Warwick 1980, Lecture Notes in Mathematics 898, Springer, pp. 366-381"
doi: 10.1007/BFb0091924
url: "https://www.math.ucdavis.edu/~saito/data/synchrosqueezing/takens_detect-strange-attractors-turbulence.pdf"
summary: "Proves that for a generic dynamical system on a compact manifold and a generic measured quantity, the values of this one quantity at a few successive times determine the state of the system."
review: draft
---

## What it shows

The state of a system is a point of a compact manifold, and it moves by a map or by a differential equation. We do not see the state, only one number that is a smooth function of it, at several times. The question is what this record tells about the system. The three theorems are about generic pairs of a system and a measured quantity.

- **Discrete time.** The values of the quantity at the present and the next steps, twice as many steps as the manifold has dimensions, determine the state. More precisely, the map from the state to these values is an embedding: it is one-to-one and keeps the smooth structure (Theorem 1).
- **Continuous time.** The same holds for a differential equation and the values at the times $0,1,2,\ldots$ up to twice the dimension (Theorem 2).
- **Derivatives.** The same holds for the value and its first derivatives in time at one moment, twice as many derivatives as dimensions (Theorem 3). The author includes this theorem for completeness and does not use it.
- **One long record.** For generic choices the set that a single trajectory approaches at late times can be recovered, up to a smooth change of coordinates, from the values of the quantity at equally spaced times (Corollary 5).
- **Dimension and entropy.** The dimension of this set, in the sense of box counting, and the topological entropy of the motion on it are limits of numbers that can be counted in the record, if the trajectory starts in this set (the main theorem of Section 4). The author proposes this as a test of whether the onset of turbulence in a fluid is due to a strange attractor.

## Limits

- The theorems are about generic pairs, in which the system and the measured quantity are varied independently. They say nothing about a special family of pairs in which one determines the other, such as gradient flow observed through its own loss.
- The manifold is compact. A remark extends Theorem 1 to manifolds that are not compact if the measured quantity is a proper function.
- Generic is meant in the sense of topology: the proof gives an open and dense set of good pairs. This does not say that a random pair is good with probability one. [[sauer1991embedology]] prove such a version, and also treat sets that are not manifolds.
- The theorems need exact values. For a finite record with measurement errors the author gives a practical recipe and no theorem (Section 4).
