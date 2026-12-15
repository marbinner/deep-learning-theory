---
type: assumption
summary: One coordinate of the encoder takes a single fixed value over the whole interventional support.
axis: algorithm
source: "[[ahuja2023interventional]]"
locator: "Constraint 5.1"
review: draft
---

In a [[Causal representation model (definition)|causal representation model]] with a [[Polynomial reconstruction autoencoder|reconstruction autoencoder]], one coordinate $k$ of the encoder output, $\hat z_k = \psi_k(x)$, takes the same fixed value for every $x$ in the interventional support $\mathcal{X}^{(i)}$.

```quote
The encoder’s $k^{th}$ component $f_{k}(x)$ denoted as $\hat{z}_{k}$ is required to take some fixed value $z^{\dagger}$ for all $x\in\mathcal{X}^{(i)}$. Formally stated $f_{k}(x)=z^{\dagger},\forall x\in\mathcal{X}^{(i)}$.
```

## Remarks

The source calls this Constraint 5.1. It is a condition on the `algorithm`: the encoder is constrained so that its $k$-th component is constant on the interventional support, mimicking the geometric signature of a $do$ intervention. The source emphasizes that the learner need not know which component is intervened or what value it takes; it calls the fixed value `z^{\dagger}`.

This constraint is used together with [[Polynomial reconstruction autoencoder]] and the assumptions on the latent support.
