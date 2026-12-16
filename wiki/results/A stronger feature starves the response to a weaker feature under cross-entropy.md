---
type: result
summary: "In a linearized network trained with ridge-regularized cross-entropy on two coupled features, increasing the squared strength of the stronger feature decreases the response to the weaker one at the optimum."
rigor: proved
kind: theorem
provenance: published
source: "[[pezeshki2021gradient]]"
locator: "Theorem 2"
assumes: ["[[Two coupled feature directions of unequal strength]]", "[[Deep fully connected network linearized around its Gaussian initialization]]", "[[Wide hidden layers]]", "[[Ridge-regularized binary cross-entropy loss]]", "[[Training reaches the optimum of ridge-regularized cross-entropy]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Feature discovery under competition]]", "[[Simplicity bias]]"]
shows: ["[[Gradient starvation]]"]
review: draft
---

Consider the two coupled feature directions of [[Two coupled feature directions of unequal strength]] in the linearized deep network of [[Deep fully connected network linearized around its Gaussian initialization]] at infinite width, trained with the [[Ridge-regularized binary cross-entropy loss]] to the optimum of [[Training reaches the optimum of ridge-regularized cross-entropy]]. If $s_1^2>s_2^2$ and the two features are coupled as in the rotation matrix of that condition, then

$$\frac{\mathrm{d}z_2^\star}{\mathrm{d}(s_1^2)}<0,$$

where $z_2^\star$ is the network's response to feature $2$ at the training optimum. Thus strengthening the stronger feature lowers the response to the weaker one, which the source calls gradient starvation.

```quote
Consider a neural network in the linear regime, trained under cross-entropy loss for a binary classification task. With definition 1, assuming coupling between features 1 and 2 as in Eq. 15 and $s_{1}^{2}>s_{2}^{2}$, we have,
[...]
which implies GS.
While Thm. 2 outlines conditions for GS in two dimensional feature space, we note that the same rationale naturally extends to higher dimensions, where GS is defined pairwise over feature directions.
```

> [!notation]
> - $s_1$ and $s_2$ — the strengths of the two features, as in [[Two coupled feature directions of unequal strength]].
> - $z_2^\star$ — the response of the network to feature $2$ at the training optimum.

## Proof

The source derives the response $z_j^\star$ from the fixed point of the dual variational dynamics of the ridge-regularized cross-entropy loss (Section 3.2 and Appendix C), perturbs the coupling matrix around a decoupled system (Lemma 1 and Appendix C), and differentiates the response to feature $2$ with respect to the squared strength $s_1^2$ of the stronger feature at the fixed point.

## Remarks

The statement is about the response at the training optimum of the linearized model and a two-dimensional feature space; the source says the same rationale extends pairwise to higher dimensions but proves the two-feature case. It is also an optimum statement rather than a finite-time trajectory: it says the stronger feature lowers the learned response to the weaker one, not that the weaker feature is never represented at any earlier time.
