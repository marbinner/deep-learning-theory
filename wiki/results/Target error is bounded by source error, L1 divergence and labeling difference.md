---
type: result
summary: For any hypothesis, its target error is at most its source error plus the L1 divergence between the input distributions and the smaller labeling-function difference.
rigor: proved
kind: theorem
provenance: published
source: "[[Ben-David et al. 2010]]"
locator: "Theorem 1"
assumes: ["[[Source and target domains]]", "[[Absolute-difference error on a domain]]"]
independent-of: [architecture, initialization, algorithm, regime]
uses: ["[[Population risk]]"]
quantity: ["[[Population risk]]"]
models: []
architectures: []
review: draft
---

For any hypothesis $h$ on the source and target domains $(\mathcal{D}_0, g_0)$ and $(\mathcal{D}_1, g_1)$,

$$R_1(h) \le R_0(h) + d_1(\mathcal{D}_0, \mathcal{D}_1) + \min\Bigl\{ \mathbb{E}_{x \sim \mathcal{D}_0}\bigl[\lvert g_0(x) - g_1(x) \rvert\bigr], \; \mathbb{E}_{x \sim \mathcal{D}_1}\bigl[\lvert g_0(x) - g_1(x) \rvert\bigr] \Bigr\},$$

where $d_1(\mathcal{D}_0, \mathcal{D}_1)$ is twice the supremum over measurable sets of the difference between the probabilities that $\mathcal{D}_0$ and $\mathcal{D}_1$ give the set, the $L_1$ divergence.

```quote
Theorem 1 For a hypothesis $h$, $\epsilon_T(h) \le \epsilon_S(h) + d_1(D_S, D_T) + \min\bigl\{ \mathbb{E}_{D_S}\bigl[|f_S(x) - f_T(x)|\bigr], \mathbb{E}_{D_T}\bigl[|f_S(x) - f_T(x)|\bigr] \bigr\}$. Proof See Appendix. In this bound, the first term is the source error, which a training algorithm might seek to minimize, and the third is the difference in labeling functions across the two domains, which we expect to be small.
```

> [!notation]
> - $d_1$ — the $L_1$ divergence between two distributions: twice the largest difference in the probability they give a measurable set.

## Proof

In the source (Appendix, proof of Theorem 1), write $R_i(h, g_1) = \mathbb{E}_{x \sim \mathcal{D}_i}\lvert h(x) - g_1(x) \rvert$ for $i \in \{0, 1\}$, so that $R_0(h, g_0) = R_0(h)$ and $R_1(h, g_1) = R_1(h)$. Adding and subtracting $R_0(h, g_1)$ gives

$$R_1(h) = R_0(h) + \bigl(R_0(h, g_1) - R_0(h, g_0)\bigr) + \bigl(R_1(h, g_1) - R_0(h, g_1)\bigr)$$

$$\le R_0(h) + \mathbb{E}_{x \sim \mathcal{D}_0}\bigl[\lvert g_1(x) - g_0(x) \rvert\bigr] + \bigl\lvert R_1(h, g_1) - R_0(h, g_1) \bigr\rvert.$$

The last difference is at most $d_1(\mathcal{D}_0, \mathcal{D}_1)$ as in the source: it is bounded by the integral of the absolute difference of the two densities, which equals $d_1(\mathcal{D}_0, \mathcal{D}_1)$, because $\lvert h(x) - g_1(x) \rvert \le 1$. Doing the same with $\mathcal{D}_1$ in place of $\mathcal{D}_0$ gives the other term of the minimum.

## Remarks

- The source writes the divergence as `d_1`, the labeling functions as `f_S, f_T` and the domain errors as `epsilon_S, epsilon_T`; this note writes $d_1$, $g_0, g_1$ and $R_0, R_1$.
- The source gives two disadvantages of the $L_1$ divergence: it cannot be estimated accurately from finite samples of arbitrary distributions, and it is an overly strict measure that unnecessarily inflates the bound because it takes a supremum over all measurable subsets. Both concerns motivate the classifier-induced divergence of [[H-divergence]].
