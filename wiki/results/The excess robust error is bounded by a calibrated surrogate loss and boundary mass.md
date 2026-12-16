---
type: result
summary: For a classification-calibrated surrogate loss, excess robust error over the Bayes standard error is at most a nondecreasing transform of excess surrogate risk plus the boundary error.
rigor: proved
kind: theorem
provenance: published
source: "[[zhang2019theoretically]]"
locator: "Theorem 3.1, Section 3.1"
assumes: ["[[Classification-calibrated loss]]", "[[Binary classification task]]"]
uses: ["[[Robust classification error]]", "[[Robust error splits into standard error and boundary error]]"]
independent-of: [data, algorithm, architecture, initialization, regime]
quantity: ["[[Robust classification error]]"]
review: draft
---

Let $(x,y)\sim\mathcal{D}$ be a [[Binary classification task|binary classification distribution]] with labels in $\{\pm1\}$, let $\tilde\ell$ be a nonnegative [[Classification-calibrated loss|classification-calibrated]] surrogate loss with $\tilde\ell(0)\ge1$, and let $\psi:[0,1]\to[0,\infty)$ be the nondecreasing transform of $\tilde\ell$ from the source, with $\psi(0)=0$ and inverse $\psi^{-1}$. For any measurable score function $f:\mathcal{X}\to\mathbb{R}$ and any $\gamma>0$, the excess [[Robust classification error|robust classification error]] over the least standard classification error $\beta_{\mathrm{std}}^\star$ satisfies

$$\beta(f)-\beta_{\mathrm{std}}^\star\le \psi^{-1}\bigl(R_{\tilde\ell}(f)-R_{\tilde\ell}^\star\bigr)+\mathbb{P}_{(x,y)\sim\mathcal{D}}\bigl[f(x)y>0\text{ and }\exists x':\lVert x'-x\rVert\le\varepsilon,\ f(x)f(x')\le0\bigr]$$

$$\le \psi^{-1}\bigl(R_{\tilde\ell}(f)-R_{\tilde\ell}^\star\bigr)+\mathbb{E}_{(x,y)\sim\mathcal{D}}\max_{\lVert x'-x\rVert\le\varepsilon}\tilde\ell\bigl(f(x')f(x)/\gamma\bigr),$$

where $R_{\tilde\ell}(f)=\mathbb{E}\tilde\ell(f(x)y)$ and $R_{\tilde\ell}^\star=\min_f R_{\tilde\ell}(f)$.

> [!notation]
> - $\tilde\ell$ — the surrogate loss on the signed score; the source writes it `\phi`.
> - $\psi$ — the nondecreasing transform of the classification-calibrated loss, used to convert excess surrogate risk into excess 0-1 error.
> - $\beta$ — the robust classification error, and $\beta_{\mathrm{std}}^\star$ the least standard classification error over measurable classifiers (the Bayes error).
> - $\varepsilon$ — the perturbation radius.
> - $\gamma$ — a positive scale in the surrogate argument; the source writes it `\lambda`.

```quote
Let $\mathcal{R}_{\phi}(f):=\mathbb{E}\phi(f(\bm{X})Y)$ and $\mathcal{R}_{\phi}^{*}:=\min_{f}\mathcal{R}_{\phi}(f)$. Under Assumption 1, for any non-negative loss function $\phi$ such that $\phi(0)\geq 1$, any measurable $f:\mathcal{X}\rightarrow\mathbb{R}$, any probability distribution on $\mathcal{X}\times\{\pm 1\}$, and any $\lambda>0$, we have11
1

We study the population form of the risk functions, and mention that by incorporating the generalization theory for classification-calibrated losses [BJM06] one can extend the analysis to finite samples. We leave this analysis for future research.

$$\vskip-8.5359pt\begin{split}\mathcal{R}_{\mathrm{rob}}(f)-\mathcal{R}_{\mathrm{nat}}^{*}&\leq\psi^{-1}(\mathcal{R}_{\phi}(f)\hskip-2.84544pt-\hskip-2.84544pt\mathcal{R}_{\phi}^{*})\hskip-2.84544pt+\hskip-2.84544pt\Pr[\bm{X}\hskip-2.84544pt\in\hskip-2.84544pt\mathbb{B}(\mathrm{DB}(f),\epsilon),f(\bm{X})Y>0]\\
&\leq\psi^{-1}(\mathcal{R}_{\phi}(f)\hskip-2.84544pt-\hskip-2.84544pt\mathcal{R}_{\phi}^{*})+\mathbb{E}\max_{\bm{X}^{\prime}\in\mathbb{B}(\bm{X},\epsilon)}\phi(f(\bm{X}^{\prime})f(\bm{X})/\lambda).\end{split}$$
```

## Proof

In the source, Section 3.1. The proof combines the decomposition of the robust error into standard error and boundary error with the inequality between excess 0-1 error and excess calibrated surrogate risk, and bounds the boundary probability by the maximum of the surrogate loss over the perturbation ball. The theorem is population-level; the source leaves finite-sample generalization for future work.

## Remarks

- The source writes the loss as `\phi`, the risk as `\mathcal{R}_\phi`, the least risk as `\mathcal{R}_\phi^*`, the standard Bayes error as `\mathcal{R}_{\mathrm{nat}}^*` and the scale as `\lambda`; this note writes $\tilde\ell$, $R_{\tilde\ell}$, $R_{\tilde\ell}^\star$, $\beta_{\mathrm{std}}^\star$ and $\gamma$.
- The two terms on the right separate the two geometric costs: the first measures how far the score is from a surrogate-optimal predictor, and the second measures the mass of data within the perturbation radius of the decision boundary weighted by the surrogate loss there. The source uses the second term to justify the TRADES objective (Section 4).
- The bound is a trade-off statement in the sense that reducing the boundary term by making the score flatter around data tends to raise the surrogate risk on clean data, whose excess is measured by the first term. The source's Theorem 3.2 shows the bound is tight up to an arbitrarily small constant for losses vanishing at infinity.
