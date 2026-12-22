---
type: paper
title: "Dynamics of Learning Near Singularities in Layered Networks"
authors: [Haikun Wei, Jun Zhang, Florent Cousseau, Tomoko Ozeki, Shun-ichi Amari]
year: 2008
venue: "Neural Computation 20(3), 813-843"
doi: "10.1162/neco.2007.12-06-414"
summary: "Computes the trajectories of learning near the parameters at which two hidden units are equal, and tells which of these points attract and which repel."
review: draft
---

## What it shows

- Networks with exchangeable hidden units have critical lines on which two units are equal and only the split of their output weights changes.
- Theorem 1: if the target can be represented on the line, the whole line is stable. Otherwise a matrix of second derivatives decides. If it has eigenvalues of both signs, all points of the line are saddles. If it is definite, the line has a part that attracts and a part that repels.
- Two kinds of plateaus follow: one on the singularity and one near it, depending on the stability and on the start (abstract).

## Limits

- The analysis is local, near the critical line and for the averaged learning equations.
- It treats one pair of hidden units.
