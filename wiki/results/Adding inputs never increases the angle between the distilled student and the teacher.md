---
type: result
summary: In linear distillation, adding inputs to the transfer set never increases the angle between the student's weight vector and the teacher's.
rigor: proved
kind: lemma
provenance: published
source: "[[phuong2021towards]]"
locator: "Lemma 1"
assumes: ["[[Knowledge distillation (definition)]]", "[[Linear teacher]]", "[[Linear predictor]]", "[[Cross-entropy loss]]", "[[Gradient flow (definition)]]", "[[Zero initialization]]", "[[Inputs with a density]]"]
independent-of: [regime]
about: ["[[Knowledge distillation]]"]
review: draft
---

In the setting of [[A distilled linear student recovers the teacher's weight vector]], let $\hat w(X)$ be the weight vector of the student trained on a transfer set $X$ of full rank, so that its rank is $\min(n, d)$, and let $\bar\alpha$ be the unsigned angle between two vectors. If the inputs of $X_-$ are among the inputs of $X_+$, then

$$\bar\alpha(w^\star, \hat w(X_+)) \leq \bar\alpha(w^\star, \hat w(X_-)) .$$

So adding inputs to a transfer set never turns the distilled student's weight vector away from the teacher's.

```quote
Let $\hat{\mathbf{w}}(\mathbf{X})$ denote the distillation solution $\hat{\mathbf{w}}$ as a function of the training data $\mathbf{X}$.
Then, for any full-rank datasets $\mathbf{X}_{-}\in\mathbb{R}^{d\times n_{-}}$ and $\mathbf{X}_{+}\in\mathbb{R}^{d\times n_{+}}$ such that $\mathbf{X}_{-}$ is contained in $\mathbf{X}_{+}$,

$$\bar{\alpha}(\mathbf{w}_{*},\hat{\mathbf{w}}(\mathbf{X}_{+}))\leq\bar{\alpha}(\mathbf{w}_{*},\hat{\mathbf{w}}(\mathbf{X}_{-})).$$
```

> [!notation]
> - $\bar\alpha(w^\star, x)$ — the unsigned angle between two vectors, in $[0, \pi/2]$.

## Proof

In the source, Section 4.3. The distilled weight vector is the projection of $w^\star$ onto the span of the transfer inputs. A larger transfer set has a larger span, so the projection is at least as close in angle to $w^\star$: the cosine of the angle is the norm of the projection of $w^\star$ onto the span divided by $\lVert w^\star \rVert$, and adding a vector to the span cannot decrease that norm.

## Remarks

- The source calls this property *strong monotonicity* and says that it is specific to distillation: it does not hold for training on hard labels.
- The statement is about the angle and not about the transfer risk: the source treats the angle as a proxy for the risk, and uses this lemma to prove [[The transfer risk of a distilled linear student is bounded by the angle of the data to the teacher]].
- The source states it for full-rank datasets in $\mathbb{R}^{d \times n}$, with the samples as columns. In the wiki's matrix $X$, with one sample to a row, the condition is that the rows of $X$ span a subspace of dimension $\min(n, d)$.
