---
type: result
summary: If the loss of a model lies in the RKHS of a kernel, the worst expected loss over an MMD ball of radius ε around P is at most the nominal expected loss plus ε times the RKHS norm of the loss.
rigor: proved
kind: corollary
provenance: published
source: "[[staib2019distributionally]]"
locator: "Section 3.1, Theorem 3.1 and Corollary 3.2"
assumes: ["[[The loss lies in the reproducing kernel Hilbert space]]", "[[Reproducing kernel Hilbert space (definition)]]"]
independent-of: [data, target, initialization, algorithm, regime]
uses: ["[[Maximum mean discrepancy]]", "[[Distributionally robust optimization (definition)]]"]
about: ["[[Distributionally robust optimization]]"]
review: draft
---

Let $k$ be a kernel with reproducing kernel Hilbert space $\mathcal{H}$, let $\ell_f\in\mathcal{H}$ be the loss of a model $f$ viewed as a function of the input, and let $P$ be a probability distribution on $\mathcal{X}$. For every radius $\varepsilon>0$,

$$\sup_{Q:\operatorname{MMD}(P,Q)\le\varepsilon}\mathbb{E}_{x\sim Q}[\ell_f(x)]\le\mathbb{E}_{x\sim P}[\ell_f(x)]+\varepsilon\lVert\ell_f\rVert_{\mathcal{H}},$$

and therefore

$$\inf_f\ \sup_{Q:\operatorname{MMD}(P,Q)\le\varepsilon}\mathbb{E}_{x\sim Q}[\ell_f(x)]\le\inf_f\left(\mathbb{E}_{x\sim P}[\ell_f(x)]+\varepsilon\lVert\ell_f\rVert_{\mathcal{H}}\right).$$

Here the supremum runs over probability distributions $Q$ on $\mathcal{X}$, and $\operatorname{MMD}$ is the [[Maximum mean discrepancy]] of the kernel $k$.

```quote
#### Corollary 3.2 .

Let $\ell_{f}\in\mathcal{H}$, let $\mathbb{P}$ be a probability distribution, and fix $\epsilon>0$. Then,

$\displaystyle\sup_{\mathbb{Q}:d_{\mathrm{MMD}}(\mathbb{P},\mathbb{Q})\leq\epsilon}\mathbb{E}_{x\sim\mathbb{Q}}[\ell_{f}(x)]\;$
$\displaystyle\leq\;\mathbb{E}_{x\sim\mathbb{P}}[\ell_{f}(x)]+\epsilon\lVert\ell_{f}\rVert_{\mathcal{H}}\qquad\text{and therefore}$

(10)

$\displaystyle\quad\inf_{f}\sup_{\mathbb{Q}:d_{\mathrm{MMD}}(\mathbb{P},\mathbb{Q})\leq\epsilon}\mathbb{E}_{x\sim\mathbb{Q}}[\ell_{f}(x)]\;$
$\displaystyle\leq\;\inf_{f}\mathbb{E}_{x\sim\mathbb{P}}[\ell_{f}(x)]+\epsilon\lVert\ell_{f}\rVert_{\mathcal{H}}.$

(11)
```

> [!notation]
> - $P$ — a probability distribution on the data space.
> - $Q$ — a probability distribution on the data space.
> - $\varepsilon$ — the radius of the MMD ball around $P$, a positive number; the source writes `\epsilon`.

## Proof

The source proves the statements in Section 3.1. Fact 2.1 identifies the MMD with the Hilbert-space distance between mean embeddings $\mu_P$ and $\mu_Q$. Equation (8) relaxes the adversary over probability distributions in the MMD ball to all Hilbert-space elements $\mu_Q$ within distance $\varepsilon$ of $\mu_P$, and Theorem 3.1 evaluates that supremum as $\langle\ell_f,\mu_P\rangle_{\mathcal{H}}+\varepsilon\lVert\ell_f\rVert_{\mathcal{H}}$, using the reproducing property. Taking the infimum over $f$ gives Corollary 3.2.

## Remarks

- The inequality is an upper bound on the distributional adversary, because the adversary is enlarged to all mean embeddings in the Hilbert ball; not every element of $\mathcal{H}$ is a mean embedding of a probability distribution (Theorem 3.1). Equality holds for the relaxed problem.
- The bound penalizes the RKHS norm of the loss $\ell_f$, not the norm or complexity of the model $f$ itself. The assumption that $\ell_f\in\mathcal{H}$ is what makes the Hilbert-space argument apply.
- The result is a worst-case bound for a fixed radius $\varepsilon$; combining it with a concentration bound that places $P$ in the MMD ball around the empirical distribution yields a high-probability population bound (Corollary 3.1 of the source). The source applies the bound to Gaussian kernel ridge regression in Section 4.
