---
type: result
summary: For balanced binary classification with arbitrary measurable classifiers, the least robust classification error equals half of one minus the adversarial transport cost between the class conditionals.
rigor: proved
kind: theorem
provenance: published
source: "[[bhagoji2019lower]]"
locator: "Theorem 1, Section 3.2"
assumes: ["[[Balanced binary classification on a metric space]]"]
uses: ["[[Adversarial transport cost between class conditionals]]", "[[Robust classification error]]"]
independent-of: [algorithm, architecture, initialization, objective, regime]
quantity: ["[[Robust classification error]]"]
review: draft
---

Let $\mathcal{X}$ be a Polish space, let $N$ be an upper-hemicontinuous neighborhood map on $\mathcal{X}$ with nonempty closed values, and let $p_0,p_1$ be the class-conditional distributions of a [[Balanced binary classification on a metric space|balanced binary classification task]]. Then the infimum of the [[Robust classification error|robust classification error]] against perturbations in $N(x)$ over all measurable classifiers is

$$\inf_h\beta(h)=\frac{1}{2}\bigl(1-T_N(p_0,p_1)\bigr),$$

where $T_N$ is the [[Adversarial transport cost between class conditionals|adversarial transport cost]], and the infimum is attained by a measurable classifier $h:\mathcal{X}\to\{\pm1\}$.

> [!notation]
> - $N$ — the neighborhood map: $N(x)$ is the set of inputs the adversary may move $x$ to.
> - $p_0$ — the class-conditional distribution of the inputs carrying the negative label.
> - $p_1$ — the class-conditional distribution of the inputs carrying the positive label.
> - $T_N(p_0,p_1)$ — the adversarial transport cost between $p_0$ and $p_1$.
> - $h$ — a measurable classifier from $\mathcal{X}$ to $\{\pm1\}$.

```quote
#### Theorem 1 .

Let $\mathcal{X}$ and $\tilde{\mathcal{X}}$ be Polish spaces and let $N:\mathcal{X}\to 2^{\tilde{\mathcal{X}}}$ be an upper-hemicontinuous neighborhood function such that $N(x)$ is nonempty and closed for all $x$.
For any pair of distributions $P_{X_{1}}$,$P_{X_{-1}}$ on $\mathcal{X}$,

$$(C_{N}\circ C_{N}^{\top})(P_{X_{1}},P_{X_{-1}})=1-2\inf_{h}L(N,h,P)$$

where $h:\tilde{\mathcal{X}}\to\{1,-1\}$ can be any measurable function.
Furthermore there is some $h$ that achieves the infimum.
```

## Proof

In the source, Appendix A (Section A). The proof establishes the equality through Kantorovich duality: the degraded classifier defines admissible potential functions for the cost that charges one when two perturbation neighborhoods are disjoint, and conversely a coupling of the class conditionals whose pairs have disjoint neighborhoods yields a lower bound on the error of any classifier by a matching argument. The finite-space case is equivalent to the König–Egerváry theorem, as the source notes after the theorem.

## Remarks

- In the source, `L(N,h,P)` is the adversarial classification error and the transport cost is written as the composition of `c_N` with its transpose on `P_{X_1}` and `P_{X_{-1}}`; this note writes $\beta(h)$ and $T_N(p_0,p_1)$, and identifies the two class-conditionals with the negative and positive classes.
- The characterization optimizes over all measurable classifiers. For a restricted hypothesis class $\mathcal{H}$, the same transport cost bounds from below the minimum error over $\mathcal{H}$, as the source says; equality needs the optimal classifier to lie in the class.
- The theorem reduces the accuracy-robustness question to a property of the two class-conditional distributions and the geometry of the perturbation neighborhood; no classifier or training procedure appears on the right-hand side. When the perturbation ball is the closed metric ball of radius $\varepsilon$ in a geodesic metric space, $T_N$ coincides with the transport cost of [[pydi2020adversarial]], which charges one when two coupled inputs are more than $2\varepsilon$ apart (Definition 1); in a general metric space the two costs can differ ([[Adversarial transport cost between class conditionals]]). When the two costs coincide, the optimum is attained by a measurable set ([[pydi2020adversarial]], Theorem 2).
