---
type: result
summary: For a wide two-layer ReLU student fitting a teacher with orthonormal weights and uniform unit-sphere inputs in d dimensions, any two global minima are joined by a path of at most four linear pieces inside the zero-loss manifold.
rigor: proved
kind: theorem
provenance: published
source: "[[lin2024exploring]]"
locator: "Theorem 9"
assumes: ["[[Two-layer ReLU network with a unit readout]]", "[[Realizable target of a two-layer ReLU network]]", "[[Inputs uniform on the unit sphere in d dimensions]]", "[[Squared loss]]", "[[Width at least twice the teacher width minus one]]"]
independent-of: [initialization, algorithm]
supports: ["[[The low-loss region of a trained network is one connected component]]"]
models: ["[[Teacher-student setup]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Mode connectivity]]"]
review: draft
---

Take a [[Two-layer ReLU network with a unit readout|two-layer ReLU network]] of width $m$ fitting a [[Realizable target of a two-layer ReLU network|two-layer ReLU teacher]] of width $q$ with orthonormal weight vectors, with inputs drawn as in [[Inputs uniform on the unit sphere in d dimensions]] and the [[Squared loss]]. Under the width condition [[Width at least twice the teacher width minus one]], any two global minima of the population risk are 4-piece linearly connected: there is a path between them with at most four straight-line segments that lies entirely in the zero-loss manifold
$$\mathcal{M}=\{\theta\in\mathbb{R}^{m\times d}:\mathcal{R}(\theta)=0\}.$$
In particular, the lowest sublevel set of the population risk, its set of global minima, is path connected.

```quote
Suppose $m\geq 2M-1$, then any two global minima are $4$-PL connected.

The proof is deferred to Appendix A.3.
```

## Proof

The source proves the theorem in Appendix A.3: it uses the characterization of the global minima manifold of Theorem 6 to merge student neurons of a minimum onto the teacher directions and constructs intermediate global minima so that each consecutive pair is joined by a straight line inside the manifold, producing a path of at most four linear pieces.


> [!notation]
> - $\mathcal{M}$ — the zero-loss manifold, the set of global minima of the population risk.
> - $\mathcal{R}$ — the population risk of the student network.

## Remarks

- The source writes the teacher width as `M` and the student width as `m`; this note writes $q$ for the teacher width, matching [[Realizable target of a two-layer ReLU network]], and keeps $m$ for the student width.
- Theorem 8 of the source gives a stronger two-piece path when the two minima are drawn independently and uniformly from $\mathcal{M}$ and $m>q$, with probability at least $1-q((q^{2}-1)/q^{2})^{m-2q}$. Theorem 11 gives a common center with two-piece linear paths to any $k$ minima when $m\ge kq$.
- The result concerns connectivity of the global minima manifold, the sublevel set at threshold zero, for a realizable teacher-student model. It does not bound the loss barrier between points of a sublevel set at a positive threshold, and it says nothing about minima that are not global.
