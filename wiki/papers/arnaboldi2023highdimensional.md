---
type: paper
title: "From high-dimensional & mean-field dynamics to dimensionless ODEs: A unifying approach to SGD in two-layers networks"
authors: [Luca Arnaboldi, Ludovic Stephan, Florent Krzakala, Bruno Loureiro]
year: 2023
venue: "Proceedings of the 36th Conference on Learning Theory (COLT 2023), PMLR 195:1199-1227"
arxiv: "2302.05882"
doi:
summary: "Shows that one set of equations for the overlaps describes one-pass SGD on a two-layer network at a small learning rate, a high dimension or a large width, and reduces it to fewer equations for wide networks."
review: draft
---

## What it shows

A two-layer network learns a two-layer teacher with a few units from Gaussian inputs, by SGD on examples that are each used once. The output weights are fixed at one.

- **Theorem 3.1**: the overlaps of the weight vectors stay close to the solution of a system of differential equations. The distance is given as at most $\mathrm{e}^{Ct}\sqrt{\eta/(md)}$ after a time $t$ that counts $md/\eta$ steps as one unit. The paper quotes this theorem from [[veiga2022phase]] and does not prove it. What is proved there is a bound on the expected distance, with a factor $\log m$ more ([[SGD on a two-layer network stays near its limit equations up to an error that grows exponentially with time]]).
- **What follows**: the bound takes no limit. The same equations therefore describe a learning rate that goes to zero, a dimension that grows, and a width that grows, as long as $\eta/(md)$ is small (Section 3).
- **Theorem 3.5**: for a wide network the equations can be cut down to the overlaps with the teacher and one squared length for each unit ([[The risk of a wide two-layer network follows equations for its overlaps with the teacher and one length for each unit]]).
- **Section 3.2**: the equations for the overlaps do not contain the input dimension. It enters through the start only, since a random unit has an overlap of order $1/\sqrt d$ with a teacher unit.

> [!notation]
> - $C$ — a constant that does not depend on the training time.

## Limits

- Both bounds grow exponentially with the training time. They say nothing after a time of the order of the logarithm of $md/\eta$, or of the smaller of $m$ and $d$.
- Theorem 3.1 assumes that the weight vectors stay bounded during the run. The paper checks this in simulations or enforces it with weight decay.
- The activation is bounded with two bounded derivatives, which excludes the ReLU.
- The theorems are written for output weights that do not move. The paper says that the extension is direct.
