---
type: assumption
summary: Inputs drawn from one compact manifold, a Lipschitz target on it without noise, a learned model that is Lipschitz, and a Lipschitz loss that vanishes at the target.
source: "[[bahri2024explaining]]"
locator: "Section 2.2 and Theorems 2 and 3 (as proved in Appendix D)"
assumes: ["[[Inputs uniform on a compact manifold]]", "[[Noiseless Lipschitz target function]]", "[[Lipschitz learned model]]", "[[Lipschitz loss that vanishes at the target]]"]
review: draft
---

What the two bounds of the source on resolution-limited scaling share:

- the training and test inputs are [[inputs uniform on a compact manifold]];
- the labels come from a [[noiseless Lipschitz target function]] — the source writes the target as $y=\mathcal{F}(x)$ with no noise in it, and its theorems take $\mathcal{F}$ Lipschitz; "noiseless" is this wiki's reading of that, not a word the source uses as a condition;
- training returns a [[Lipschitz learned model]];
- the loss is a [[Lipschitz loss that vanishes at the target]].

```quote
In this section we consider training and test data drawn uniformly from a compact $d$-dimensional manifold, $x\in\mathcal{M}_{d}$, and targets given by some smooth function $y=\mathcal{F}(x)$ on this manifold. [...] Let $\ell(f)$, $f$ and $\mathcal{F}$ be Lipschitz with constants $K_{L}$, $K_{f}$, and $K_{\mathcal{F}}$ and $\ell(\mathcal{F})=0$. Further let $\mathcal{D}$ be a training dataset of size $D$ sampled i.i.d from $\mathcal{M}_{d}$ and let $f(x)=\mathcal{F}(x)\,\,\forall x\in\mathcal{D}$,
then $L(D)=\mathcal{O}\left(K_{L}\textrm{max}{(K_{f},K_{\mathcal{F}})}D^{-1/d}\right)$. [...] Let $\ell(f)$, $f$ and $\mathcal{F}$ be Lipschitz with constants $K_{L}$, $K_{f}$, and $K_{\mathcal{F}}$. Further let $f(x)=\mathcal{F}(x)$ for $P$ points sampled i.i.d from $\mathcal{M}_{d}$
then $L(P)=\mathcal{O}\left(K_{L}\textrm{max}{(K_{f},K_{\mathcal{F}})}P^{-1/d}\right)$.
```

## Remarks

- Together the four conditions turn the distance between a test point and the nearest point at which the model equals the target into a bound on the loss: the loss at a test point is at most the Lipschitz constant of the loss times the sum of the Lipschitz constants of the model and the target, times that distance, and the mean distance from a test point to the nearest of $n$ training points on a $d$-dimensional manifold is $O(n^{-1/d})$ (Appendix D).
- Where the model equals the target is not in the list, because the two bounds differ in it: at the training points for the bound in the dataset size ([[interpolation of the training data]]), and at as many sampled points as the model has parameters for the bound in the model size ([[agreement with the target at as many sampled points as parameters]]).
