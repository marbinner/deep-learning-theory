---
type: result
summary: In the unconstrained features model with the squared loss, every state of strong neural collapse has zero empirical risk and satisfies the four neural-collapse properties.
rigor: proved
kind: lemma
provenance: published
source: "[[mixon2022neural]]"
locator: "Lemma 1"
assumes: ["[[Unconstrained last-layer features]]", "[[Balanced class sizes]]", "[[Squared loss]]"]
uses: ["[[Strong neural collapse]]", "[[The four properties of neural collapse]]"]
review: draft
---

Consider the [[Unconstrained last-layer features|unconstrained last-layer features]] with [[Balanced class sizes|balanced classes]], trained with the squared loss, so that the empirical risk $\hat R$ is one half of the squared Frobenius distance between $W^{(L)}\Phi + b^{(L)}\mathbf{1}^\top$ and the matrix of one-hot labels. If the features, classifier and bias exhibit [[Strong neural collapse|strong neural collapse]], then $\hat R = 0$, and the last-layer features and classifier satisfy the four properties of [[The four properties of neural collapse|neural collapse]].

```quote
If $(H,W,b)$ exhibits strong neural collapse, then $R_{e}(H,W,b)=0$. [...] Strong neural collapse implies neural collapse.
```

## Proof

The source proves both claims as Lemma 1. For zero risk, substituting the three defining equations of strong neural collapse into $W^{(L)}\Phi + b^{(L)}\mathbf{1}^\top$ leaves a matrix that vanishes by the first equation. For neural collapse, take the class mean to be $\mu_c = w_c/\sqrt{N}$, where $w_c$ is row $c$ of $W^{(L)}$. The first equation gives equal norms, zero global mean and pairwise cosines $-1/(C-1)$, which is (NC2); the second gives (NC1) exactly, and with the equal norms it makes the classifier proportional to the class means, which is (NC3); the third makes the bias constant, and the equal norms turn the argmax of the classifier score into the nearest-class-center rule, which is (NC4).

## Remarks

The implication goes one way: the lemma does not say that a global minimizer of the empirical risk must exhibit strong neural collapse. That is proved separately, for the risk restricted to the invariant subspace, in the same paper.
