---
type: result
summary: Under approximate invariance, the augmented-estimator generalization bound gains a Wasserstein bias term but its Rademacher complexity can fall, giving a stated bias–variance tradeoff.
rigor: proved
kind: theorem
provenance: published
source: "[[chen2020group]]"
locator: "Theorem 18"
assumes: ["[[Approximate invariance in Wasserstein distance]]", "[[Orbit-averaged loss]]"]
independent-of: [target, architecture, initialization, regime]
about: ["[[Data augmentation theory]]"]
review: draft
---

Let $\Phi(\theta,\cdot)$ be Lipschitz uniformly over $\theta\in\mathcal{P}$ in its input, with a possibly infinite Lipschitz constant $\mathrm{Lip}(\Phi)$, and take values in $[0,1]$. Let $\hat\theta_{\mathrm{erm}}$ minimize the empirical risk of $\Phi$, and let $\hat u_n$ minimize the empirical risk of the [[Orbit-averaged loss|orbit-averaged loss]]. With probability at least $1-\delta$, the excess population risk of the augmented estimator is bounded by the classical Rademacher bound plus the invariance-bias term

$$2\,\mathrm{Lip}(\Phi)\,\mathbb{E}_{g\sim\mathbb{Q}}\mathcal{W}_1(\xi,g\xi),$$

while the difference of the two Rademacher complexities obeys, with $\Delta$ the source's variance-reduction term,

$$\mathcal{R}_n(\bar\Phi\circ\mathcal{P})-\mathcal{R}_n(\Phi\circ\mathcal{P})\leq\Delta+\mathrm{Lip}(\Phi)\,\mathbb{E}_{g\sim\mathbb{Q}}\mathcal{W}_1(\xi,g\xi),\qquad \Delta\le 0.$$

Thus augmentation adds a bias controlled by the Wasserstein distance between an input and its transformed version, while the averaged loss class can have smaller Rademacher complexity.

```quote
Theorem 18 (Rademacher bounds under approximate invariance). Let $L(\theta,\cdot)$ be Lipschitz uniformly over $\theta\in\Theta$, with a (potentially infinite) Lipschitz constant $\|L\|_{\textnormal{Lip}}$. Assume $L(\cdot,\cdot)\in[0,1]$. [...] Compared to Theorem 4, we see that there is an additional bias term due to approximate invariance. The bound can be loose, and this variance reduction term can be much smaller than zero.
```

> [!notation]
> - $\Phi(\theta,x)$ — the loss at parameters $\theta$ on input $x$; the source writes `L` for it.
> - $\mathrm{Lip}(\Phi)$ — the uniform Lipschitz constant of the loss in its input.
> - $\bar\Phi$ — the orbit-averaged loss for input $x$.
> - $\mathcal{P}$ — the parameter space; the source writes `\Theta` for it.
> - $\hat\theta_{\mathrm{erm}}$ — the unaugmented M-estimator.
> - $\hat u_n$ — the M-estimator trained on the orbit-averaged loss.
> - $\mathcal{R}_n$ — the Rademacher complexity of a loss class on $n$ examples.
> - $\delta$ — the probability with which the bound may fail.
> - $\xi$ — a generic input.
> - $\mathcal{W}_1$ — the Wasserstein-1 distance, the minimal expected transport cost between two probability measures.
> - $\Delta$ — the difference between two Rademacher complexities, bounded above by zero.

## Proof

[[chen2020group]], Theorem 18 and Appendix B.3. The proof couples the original and transformed inputs through their Wasserstein transport and compares the Rademacher complexities of the original and averaged loss classes.

## Remarks

- The bound is an upper bound; the source notes that $\Delta\le 0$ can be loose, so the displayed tradeoff does not guarantee that every augmented bound is tighter.
- The result relaxes [[Exact invariance in distribution]] by measuring the distributional mismatch with $\mathcal{W}_1$ rather than assuming it is zero.
- The theorem is a generalization bound, not a claim that the augmented estimator is universally better for every loss class and augmentation distribution.