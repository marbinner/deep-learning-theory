---
type: result
summary: For some target with s bounded derivatives, s below half the dimension, the population risk of a shallow network under gradient flow falls no faster than a power of the time whose exponent grows with the dimension.
rigor: proved
kind: theorem
provenance: published
source: "[[na2025curse]]"
locator: "Theorem 4.3"
assumes: ["[[Target with bounded derivatives up to order s]]", "[[Inputs uniform on a compact cube]]", "[[Two-layer network (definition)]]", "[[Lipschitz continuous activation]]", "[[Finite second moment of the initial parameter distribution]]", "[[Squared loss]]", "[[Wasserstein gradient flow]]", "[[Mean-field scaling]]"]
models: ["[[Two-layer network]]"]
about: ["[[Curse of dimensionality]]"]
review: draft
---

Let $s$ be a positive integer with $s < d/2$. There is a target $f^\star$ in the [[Target with bounded derivatives up to order s|unit ball of the space of functions with $s$ continuous derivatives]] on the cube $[0,1]^d$ such that, whatever the initial parameter distribution with [[Finite second moment of the initial parameter distribution|finite second moment]], the parameter distribution $\rho_t$ of a [[Two-layer network (definition)|two-layer network]] with a [[Lipschitz continuous activation]] under the [[Wasserstein gradient flow]] of the population risk $R$ or of the empirical risk $\hat R$ of the [[Squared loss|squared loss]] obeys: for every exponent greater than $4s/(d-2s)$, that power of the time times the risk is unbounded along a sequence of times as $t \to \infty$. So the population risk falls no faster than $t^{-4s/(d-2s)}$, and the exponent grows with the dimension: for a fixed accuracy, the time needed is of order the inverse accuracy to the power $(d-2s)/(4s)$.

```quote
Let $\sigma:\mathbb{R}\to\mathbb{R}$ be a Lipschitz continuous activation function and $r$ be a positive integer with $r<d/2.$ There exists a target function $\phi\in C^{r}(Q)$ with $\|\phi\|_{C^{r}}\leq 1$ such that, if the parameter measures $\pi^{t}$ with $N(\pi^{0})<\infty$ evolve by the 2-Wasserstein gradient flow of either the population or the empirical risk, then they satisfy $$\limsup_{t\to\infty}\big[t^{\gamma}\mathcal{R}_{p}(\pi^{t})\big]=\infty,$$ for all $\gamma>\frac{4r}{d-2r}$. Here, the parameter measures $\pi^{t}$ define integral representations 1 of shallow neural networks $f_{\pi^{t}}$ with activation $\sigma$ under the training to learn $\phi.$
```

## Proof

Theorem 4.3 of [[na2025curse]], proved in its Section 6.2. The proof rests on Theorem 4.1: the target is chosen so that no Barron function of a given norm approximates it better than a power of that norm. The second moment of the parameter distribution grows at most linearly in time (Lemma 5.1), so by Lemma 5.3 the Barron norm of the network at time $t$ is at most a constant times $t$, and the approximation lower bound at that norm turns into a lower bound on the risk.

## Remarks

- The source writes the parameter distribution as `\pi^{t}` and the population risk as `\mathcal{R}_{p}`; here they are $\rho_t$ and $R$, and the risk symbol is the wiki's.
- The lower bound is worst case over the target: the theorem exhibits one hard target for each $s$ and $d$, and does not say that every target in the class is hard. It holds uniformly in the width and in the number of samples, as the source says after the theorem.
- The flow is the 2-Wasserstein gradient flow of the risk in the mean-field description of the network; it is not a finite-width gradient descent, and the source says the flow captures gradient descent and stochastic gradient descent training with small step sizes (Section 7). The source proves the same bound for a finite-width shallow network with a locally Lipschitz activation in its Theorem 4.4, with the exponent adjusted by the growth of the Lipschitz constant.
- The data distribution is uniform on the cube, and the population risk is then one half of the squared $L_2$ norm (Section 3).
