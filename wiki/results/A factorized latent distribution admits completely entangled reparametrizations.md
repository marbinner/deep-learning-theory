---
type: result
summary: A latent vector with more than one coordinate and a factorized density has an infinite family of measure-preserving bijections with all partial derivatives nonzero almost everywhere.
rigor: proved
kind: theorem
provenance: published
source: "[[locatello2019challenging]]"
locator: "Theorem 1"
assumes: ["[[Factorized latent prior in more than one dimension]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
about: ["[[Causal representation learning]]"]
review: draft
---

Let $z \in \mathbb{R}^r$ be a latent vector with [[Factorized latent prior in more than one dimension|factorized latent prior in more than one dimension]]: $r > 1$, and the density of $z$ is a product of one-dimensional densities of its coordinates. Then there is an infinite family of bijections $\tau$ from the support of $z$ to itself such that every entry of the Jacobian of $\tau$ is nonzero almost everywhere, so $z$ and $\tau(z)$ are completely entangled, and $\tau(z)$ has the same distribution as $z$.

```quote
For $d>1$, let ${\mathbf{z}}\sim P$ denote any distribution which admits a density $p({\mathbf{z}})=\prod_{i=1}^{d}p({\textnormal{z}}_{i})$.
Then, there exists an infinite family of bijective functions $f:\operatorname{supp}({\mathbf{z}})\to\operatorname{supp}({\mathbf{z}})$ such that $\frac{\partial f_{i}({\bm{u}})}{\partial u_{j}}\neq 0$ almost everywhere for all $i$ and $j$ (i.e., ${\mathbf{z}}$ and $f({\mathbf{z}})$ are completely entangled) and $P({\mathbf{z}}\leq{\bm{u}})=P(f({\mathbf{z}})\leq{\bm{u}})$ for all ${\bm{u}}\in\operatorname{supp}({\mathbf{z}})$ (i.e., they have the same marginal distribution).
```

> [!notation]
> - $\tau$ — the measure-preserving bijection of the latent support.

## Proof

In the source, Appendix A. The proof maps each coordinate to the uniform distribution on $[0, 1]$ through its cumulative distribution function, applies an orthogonal matrix with all entries nonzero to the standard normal variables obtained from the uniforms, and maps back; the Jacobian of the resulting bijection has all entries nonzero almost everywhere, and choosing the orthogonal matrix from an infinite family gives infinitely many such maps.

## Remarks

The result is about the latent distribution alone. Applied to an observation model $x = g(z)$ with a nonlinear mixing function $g$, the transformation $g \circ \tau^{-1}$ gives a second generative model with the same distribution of the observations, and the source draws the consequence that unsupervised disentanglement is impossible without inductive biases on the model or the data. That consequence is stated in the source's discussion after the theorem, not in the theorem itself.

The source writes the latent dimension as `d`, which this wiki writes $r$ because $d$ is the input dimension. The theorem requires a factorized density; the source says it expects the result to extend to non-factorizing priors but does not prove that extension.
