---
type: result
summary: A two-layer ReLU network trained in the NTK regime on a linear target learns it everywhere, and not only on the training support, when the support of the training distribution meets every ray from the origin.
rigor: proved
kind: theorem
provenance: published
source: "[[xu2021how]]"
locator: "Theorem 2"
assumes: ["[[Two-layer ReLU network trained in the NTK regime]]", "[[Noiseless linear target]]", "[[Training support meets every ray from the origin]]"]
about: ["[[Extrapolation of neural networks]]"]
models: ["[[Two-layer network]]"]
review: draft
---

Let the target be the [[Noiseless linear target|noiseless linear target]] $f^\star(x) = F x$ with a single output, so that $F$ is a row vector, $F \in \mathbb{R}^{1 \times d}$, and let the support of the training distribution satisfy [[Training support meets every ray from the origin]]. Train a scalar-valued [[Two-layer ReLU network trained in the NTK regime|two-layer ReLU network]] in the neural tangent kernel regime on $n$ examples. Then

$$f(x) \longrightarrow F x \quad \text{in probability, as } n \to \infty,$$

for every input $x$. That is, the network learns the target everywhere, and not only on the training support.

```quote
Let $g(\bm{x})=\bm{\beta}^{\top}\bm{x}$ be the target function for $\bm{\beta}\in\mathbb{R}^{d}$. Suppose $\{\bm{x}_{i}\}_{i=1}^{n}$ is sampled from a distribution whose support $\mathcal{D}$ contains a connected subset $\mathcal{S}$, where for any non-zero $\bm{w}\in\mathbb{R}^{d}$, there exists $k>0$ so that $k\bm{w}\in\mathcal{S}$. If we train a two-layer ReLU MLP $f:\mathbb{R}^{d}\rightarrow\mathbb{R}$ on $\{(\bm{x}_{i},y_{i})\}_{i=1}^{n}$ with squared loss in the NTK regime, $f(\bm{x})\stackrel{{\scriptstyle p}}{{\longrightarrow}}\bm{\beta}^{\top}\bm{x}$ as $n\rightarrow\infty$.
```

## Proof

In the source, Appendix B.3: as $n$ grows, the training set converges to one that satisfies the condition of the finite version (Lemma 1, Appendix B.2), under which the minimum-norm solution in the neural tangent kernel's reproducing kernel Hilbert space is exactly the linear target; the neural tangent kernel of nearby training sets is nearby, so the learned function converges to the target.

## Remarks

- The limit is in the sample size, with the width already infinite; the theorem gives no rate in $n$.
- The source states the theorem for a scalar target, a linear function with one coefficient vector. This note writes that vector as a row $F$, because $F$ is the symbol of the [[Noiseless linear target]] and the source's own letter for the vector, `\beta`, is already the scale of the bias in the [[NTK parameterization]].
- The theorem is about a linear target. For a nonlinear target, [[A two-layer ReLU network in the NTK regime extrapolates linearly along every ray]] says that the prediction becomes linear along each ray, so it can match the target outside the training support only if the target is linear there.
- The source also proves the finite version: $2d$ examples that contain an orthogonal basis and its negative suffice for exact extrapolation (Lemma 1).
