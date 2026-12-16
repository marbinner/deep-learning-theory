---
type: definition
kind: quantity
summary: A divergence between two input distributions for a loss and hypothesis class, the largest difference in expected loss between two hypotheses of the class.
source: "[[mansour2009domain]]"
locator: "Definition 4"
uses: ["[[H-divergence]]"]
review: draft
---

Let $\mathcal{F}$ be a hypothesis class on the input space and let $\ell$ be a loss function on pairs of labels. The **discrepancy distance** between two distributions $\mathcal{D}$ and $\mathcal{D}'$ over the input space is

$$\operatorname{disc}_{\ell}(\mathcal{D}, \mathcal{D}') = \max_{h, h' \in \mathcal{F}} \Bigl\lvert \mathbb{E}_{x \sim \mathcal{D}}\bigl[\ell(h'(x), h(x))\bigr] - \mathbb{E}_{x \sim \mathcal{D}'}\bigl[\ell(h'(x), h(x))\bigr] \Bigr\rvert .$$

```quote
Let $H$ be a set of functions mapping $X$ to $Y$ and let $L\colon Y\times Y\to\mathbb{R}_{+}$ define a loss function over $Y$. The discrepancy distance $\mathrm{disc}_{L}$ between two distributions $Q_{1}$ and $Q_{2}$ over $X$ is defined by

$$\mathrm{disc}_{L}(Q_{1},Q_{2})=\max_{h,h^{\prime}\in H}\Big|{\cal L}_{Q_{1}}(h^{\prime},h)-{\cal L}_{Q_{2}}(h^{\prime},h)\Big|.$$
```

> [!notation]
> - $\operatorname{disc}_{\ell}$ — the discrepancy distance between two input distributions for the loss $\ell$.
> - $h$ — a hypothesis in the class $\mathcal{F}$.

## Remarks

- The source writes the class as `H`, the loss as `L`, the distributions as `Q_1` and `Q_2`, and the expected loss as `L_{Q_1}`. Here they are $\mathcal{F}$, $\ell$, $\mathcal{D}$ and $\mathcal{D}'$, and the expected loss is written with $\mathbb{E}$.
- The source notes that for the 0-1 classification loss the discrepancy distance coincides with the `d_A` distance for `A = H Delta H`, which is half the symmetric-difference divergence $\Delta_{\mathcal{F}\Delta\mathcal{F}}$ of [[H-divergence]].
- The source notes that $\operatorname{disc}_{\ell}$ is symmetric and satisfies the triangle inequality but need not be zero only when the distributions are equal.
