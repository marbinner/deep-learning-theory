---
type: assumption
summary: At some time during training, the learner network truncated after its first few layers has population squared error at most the square of the target error.
axis: trajectory
source: "[[allen2020backward]]"
locator: "Theorem 2, Eq. (3.1)"
review: draft
---

For a [[quadratic DenseNet|learner network]] trained by [[layerwise-pretrained SGD]] on a [[hierarchical target network]], there is a time during training at which the learner network truncated after its first $l$ layers has population squared error at most $\varepsilon^2$:

$$\mathbb{E}_{x \sim \mathcal{D}}\Bigl(G^\star(x) - \sum_{l'=2}^{l} \alpha_{l'} \, \mathbf{Sum}(F_{l'}(x))\Bigr)^2 \le \varepsilon^2 .$$

The condition is on the run, not on the setup: it says that the prefix of the network has reached the target error, and nothing about how many steps it takes or whether every run reaches it.

```quote
In the setting of Theorem 1, during the training process, suppose the first $\ell$-layers of the learner network has achieved $\varepsilon$ generalization error,

$$\text{or in symbols,}\hskip 10.00002pt\textstyle\operatornamewithlimits{\mathbb{E}}\big[\big(G^{\star}(x)-\sum_{\ell^{\prime}\leq\ell}\alpha_{\ell^{\prime}}\mathbf{Sum}(F_{\ell^{\prime}}(x))\big)^{2}\big]\leq\varepsilon^{2}\kern 5.0pt,$$

(3.1)
```

> [!notation]
> - $F$ — the learner network found by training, in the re-parameterized form of the source.

## Remarks

- The source states the condition inside Theorem 2, and the same display is Eq. (3.1) of Section 3.
- It is a condition on the trajectory because nothing in the setup guarantees that training reaches this error; the polynomial-time result says that the algorithm does reach it for the targets it covers.
- The source writes the layer index as `ℓ` and this note writes $l$, as the notation of the wiki does.
