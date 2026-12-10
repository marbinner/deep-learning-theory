---
type: result
summary: The projected Fisher divergence between the model and the data equals the sliced score matching objective plus a constant that does not depend on the parameters.
rigor: proved
kind: theorem
provenance: published
source: "[[song2020sliced]]"
locator: "Theorem 1"
assumes: ["[[Smooth data density with a finite score moment]]", "[[Differentiable model score with a decaying boundary term]]", "[[Projection vectors with a positive definite second moment]]", "[[Sliced score matching objective]]"]
independent-of: [target, initialization, regime]
about: ["[[Score matching]]"]
uses: ["[[Sliced score matching objective]]"]
review: draft
---

Under [[Smooth data density with a finite score moment]], [[Differentiable model score with a decaying boundary term]] and [[Projection vectors with a positive definite second moment]], the projected Fisher divergence

$$F(\theta; \nu) := \frac{1}{2}\mathbb{E}_{v\sim\nu}\mathbb{E}_{x\sim\mathcal{D}}\left[\left(v^\top r_\theta(x) - v^\top r(x)\right)^2\right]$$

equals the [[sliced score matching objective]] plus a constant that does not depend on $\theta$:

$$F(\theta; \nu) = J_{\mathrm{s}}(\theta; \nu) + C.$$

```quote
Theorem 1. Under some regularity conditions (Assumption 1-3 in Appendix B.2), we have

$$L(\theta;p_v)=J(\theta;p_v)+\mathrm{C},$$

where $\mathrm{C}$ is a constant w.r.t. $\theta$.
```

> [!notation]
> - $F(\theta; \nu)$ — the projected Fisher divergence between the model and the data.
> - $C$ — the constant that the equality adds, which does not depend on the parameters.

## Proof

The source proves the theorem in Appendix B.2. Expanding the square in $F$ leaves a term that does not depend on $\theta$ and a cross term between the projected model score and the projected data score. Integration by parts turns the cross term into the expectation of $v^\top \nabla_x r_\theta(x)\, v$, and the boundary term vanishes by [[Differentiable model score with a decaying boundary term]]; the paper says the assumptions are those of the score matching theorem together with the conditions on the projection vectors.

## Remarks

- The source notes that, apart from the conditions on the projection vectors, the assumptions are those of the score matching theorem, which are [[Smooth data density with a finite score moment]], [[Differentiable model score with a decaying boundary term]] and [[The score matching objective is computable from the model alone]].
- The result holds for every distribution of projection vectors that satisfies [[Projection vectors with a positive definite second moment]], including the standard normal, the Rademacher distribution and the uniform distribution on the sphere, which the source names.
- The objective is a quantity and the theorem is an identity, so it says nothing about whether the minimizer is found. The consistency of the minimizer is a separate result in the same paper, which adds a compact parameter space.
- The source's Lemma 1 shows that, when the model is well specified, identifiable and positive, the projected divergence is zero only at the true parameter; it uses the positive definiteness of the projection covariance there. That lemma is what the consistency of the estimator rests on.