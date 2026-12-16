---
type: assumption
summary: Every target function has positive-pair discrepancy at most a fixed bound, so its values on the two views of a positive pair differ little on average.
axis: target
source: "[[johnson2023contrastive]]"
locator: "Assumption 1.1"
review: draft
---

Let $z$ be an original input and let $a_1,a_2$ be two augmented views drawn independently from $\mu(\cdot\mid z)$; the positive-pair distribution is $\mu_+(a_1,a_2)=\sum_z\mu(a_1\mid z)\mu(a_2\mid z)\mu(z)$. A target function $g$ on augmented views satisfies **approximate view-invariance with parameter $\varepsilon$** if

$$\mathbb{E}_{\mu_+(a_1,a_2)}\left[\left(g(a_1)-g(a_2)\right)^2\right]\leq\varepsilon.$$

```quote
#### Assumption 1.1 (Approximate View-Invariance) .

Each target function
$g:\mathcal{A}\to\mathbb{R}$ satisfies

$$\mathbb{E}_{p_{+}(a_{1},a_{2})}\Big[\big(g(a_{1})-g(a_{2})\big)^{2}\Big]\leq\varepsilon,$$

for some fixed $\varepsilon\in[0,\infty)$, where $p_{+}(a_{1},a_{2})=\sum_{z}p(a_{1}|z)p(a_{2}|z)p(z)$.
```

> [!notation]
> - $a$ — an augmented view; $a_1$ and $a_2$ are the two views of a positive pair.
> - $z$ — an original (unaugmented) input.
> - $\mu$ — the conditional distribution of an augmented view given the original input; the source writes it `p(a|z)`.
> - $\mu_+$ — the distribution of a positive pair; the source writes it `p_+(a_1,a_2)`.
> - $g$ — a target function on augmented views.
> - $\varepsilon$ — the positive-pair discrepancy bound.

## Remarks

- The quantity on the left is the positive-pair discrepancy of $g$: zero means $g$ takes the same value on every pair of views of the same input. Provided the label $y$ is independent of the augmented view $a$ given the original input $z$ (augmentations chosen without using the label), the source shows in Appendix A that $\mathbb{E}[(g(a_1)-g(a_2))^2]\leq 2\mathbb{E}[(g(a)-y)^2]$; hence if $g(a)$ predicts the label to squared error at most $\varepsilon/2$, approximate view-invariance holds with parameter $\varepsilon$. A label whose best predictor differs between views of the same input has positive positive-pair discrepancy.
- It is a relaxation of exact invariance to augmentations and is used by [[Kernel PCA representation has excess risk bounded by augmentation discrepancy]], where $\varepsilon$ enters the excess-risk bound.
