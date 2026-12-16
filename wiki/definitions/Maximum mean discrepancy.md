---
type: definition
kind: quantity
summary: The largest difference between the expectations of two distributions over the unit ball of a reproducing kernel Hilbert space; equivalently, the distance between their kernel mean embeddings.
source: "[[staib2019distributionally]]"
locator: "Section 2, Definition 2.1 and Fact 2.1"
review: draft
---

Let $K$ be a kernel on $\mathcal{X}$ with reproducing kernel Hilbert space $\mathcal{H}$ and norm $\lVert\cdot\rVert_{\mathcal{H}}$. For probability distributions $P$ and $Q$ on $\mathcal{X}$, the **maximum mean discrepancy** between them is

$$\operatorname{MMD}(P,Q)=\sup_{h\in\mathcal{H}:\lVert h\rVert_{\mathcal{H}}\le 1}\left(\mathbb{E}_{x\sim P}[h(x)]-\mathbb{E}_{x\sim Q}[h(x)]\right)=\lVert\mu_P-\mu_Q\rVert_{\mathcal{H}},$$

where $\mu_P=\mathbb{E}_{x\sim P}[K(x,\cdot)]$ is the mean embedding of $P$ in $\mathcal{H}$.

```quote
#### Definition 2.1 .

The maximum mean discrepancy (MMD) between distributions $\mathbb{P}$ and $\mathbb{Q}$ is

$\displaystyle d_{\mathrm{MMD}}(\mathbb{P},\mathbb{Q}):=\sup_{f\in\mathcal{H}:\lVert f\rVert_{\mathcal{H}}\leq 1}\mathbb{E}_{x\sim\mathbb{P}}[f(x)]-\mathbb{E}_{x\sim\mathbb{Q}}[f(x)].$

(3)

#### Fact 2.1 .

Define the mean embedding $\mu_{\mathbb{P}}$ of the distribution $\mathbb{P}$ by $\mu_{\mathbb{P}}=\mathbb{E}_{x\sim\mathbb{P}}[k(x,\cdot)]$.
Then the MMD between distributions $\mathbb{P}$ and $\mathbb{Q}$ can be equivalently written

$\displaystyle d_{\mathrm{MMD}}(\mathbb{P},\mathbb{Q})=\lVert\mu_{\mathbb{P}}-\mu_{\mathbb{Q}}\rVert_{\mathcal{H}}.$

(4)
```

> [!notation]
> - $P$ — a probability distribution on the data space.
> - $Q$ — a probability distribution on the data space.
> - $h$ — a function in the unit ball of $\mathcal{H}$ over which the supremum is taken.
> - $\mu_P$ — the mean embedding of $P$ in $\mathcal{H}$, $\mathbb{E}_{x\sim P}[K(x,\cdot)]$.
> - $\operatorname{MMD}(P,Q)$ — the maximum mean discrepancy between $P$ and $Q$.
> - $\varepsilon$ — the radius of an MMD ball, a positive number.

## Remarks

- The source writes the kernel as `k`, the MMD as `d_{\mathrm{MMD}}` and the test function as `f`; this note writes $K$ for the kernel, $\operatorname{MMD}$ and $h$, because $k$ is an index, $f$ is the function that the model computes and $K$ is the wiki's symbol for a kernel.
- The two expressions agree because $P\mapsto\mu_P$ is linear and the supremum of $\langle h,\mu_P-\mu_Q\rangle_{\mathcal{H}}$ over $\lVert h\rVert_{\mathcal{H}}\le1$ is the norm $\lVert\mu_P-\mu_Q\rVert_{\mathcal{H}}$; the source states the equivalence as Fact 2.1.
- The definition needs the kernel and its RKHS; the result that bounds the worst-case risk bounds the losses in the same space. It is used with a ball $\{Q:\operatorname{MMD}(P,Q)\le\varepsilon\}$ in [[MMD-robust risk is at most the nominal risk plus the radius times the RKHS norm of the loss]].
