---
type: result
summary: With a balanced test distribution, the balanced error is bounded by a class average of empirical class-margin error, a Rademacher term over class margins, and a term of order one over the square root of class sample counts.
rigor: proved
kind: theorem
provenance: published
source: "[[cao2019learning]]"
locator: "Theorem 2"
assumes: ["[[Balanced test distribution]]", "[[Class-conditional distributions unchanged between training and test]]"]
uses: ["[[Classwise margin distribution]]", "[[Balanced test error]]"]
independent-of: [initialization, objective, algorithm]
quantity: ["[[Balanced test error]]"]
about: ["[[Margins under class imbalance]]"]
review: draft
---

Let $\mathcal{F}$ be a hypothesis class of scorers $f:\mathbb{R}^d\to\mathbb{R}^c$ and let the training sample have $n_j$ examples of class $j$ for $j=1,\ldots,c$. For any class-dependent margins $\nu_1,\ldots,\nu_c>0$, let $\hat L_{\nu_j,j}[f]$ be the fraction of training examples of class $j$ whose [[Classwise margin distribution|class-conditional margin]] is at most $\nu_j$, and let $\hat{\mathfrak{R}}_j(\mathcal{F})$ be the empirical Rademacher complexity of the class-$j$ margin functions on the examples of class $j$. Then with probability at least $1-\delta$ over the training sample, every $f\in\mathcal{F}$ satisfies

$$L_{\mathrm{bal}}[f]\le\frac{1}{c}\left(\sum_{j=1}^{c}\hat L_{\nu_j,j}[f]+\frac{4}{\nu_j}\hat{\mathfrak{R}}_j(\mathcal{F})+\varepsilon_j(\nu_j)\right),$$

where

$$\varepsilon_j(\nu)=\sqrt{\frac{\log\log_2\!\left(\frac{2M}{\nu}\right)+\log\frac{2c}{\delta}}{n_j}}$$

and $M=\max_{x\in\mathcal{X},f\in\mathcal{F}}\lvert f(x)\rvert$. When $\hat{\mathfrak{R}}_j(\mathcal{F})$ scales as $\sqrt{C(\mathcal{F})/n_j}$ for a complexity measure $C(\mathcal{F})$, the bound becomes

$$L_{\mathrm{bal}}[f]\le\frac{1}{c}\left(\sum_{j=1}^{c}\hat L_{\nu_j,j}[f]+\frac{4}{\nu_j}\sqrt{\frac{C(\mathcal{F})}{n_j}}+\varepsilon_j(\nu_j)\right).$$

```quote
#### Theorem 2 .

With probability $1-\delta$ over the randomness of the training data, for all choices of class-dependent margins $\gamma_{1},\ldots,\gamma_{k}>0$, all hypotheses $f\in\mathcal{F}$ will have balanced-class generalization bounded by

$\displaystyle L_{\textup{bal}}[f]\leq\frac{1}{k}\left(\sum_{j=1}^{k}\hat{L}_{\gamma_{j},j}[f]+\frac{4}{\gamma_{j}}\hat{\mathfrak{R}}_{j}(\mathcal{F})+\epsilon_{j}(\gamma_{j})\right)$

where $\epsilon_{j}(\gamma)\triangleq\sqrt{\frac{\log\log_{2}(\frac{2\max_{x\in\mathcal{X},f\in\mathcal{F}}|f(x)|}{\gamma})+\log\frac{2c}{\delta}}{n_{j}}}$ is typically a low-order term in $n_{j}$. Concretely, the Rademacher complexity $\hat{\mathfrak{R}}_{j}(\mathcal{F})$ will typically scale as $\sqrt{\frac{\textup{C}(\mathcal{F})}{n_{j}}}$ for some complexity measure $\textup{C}(\mathcal{F})$, in which case

$\displaystyle L_{\textup{bal}}[f]\leq\frac{1}{k}\left(\sum_{j=1}^{k}\hat{L}_{\gamma_{j},j}[f]+\frac{4}{\gamma_{j}}\sqrt{\frac{\textup{C}(\mathcal{F})}{n_{j}}}+\epsilon_{j}(\gamma_{j})\right)$
```

> [!notation]
> - $c$ — the number of classes.
> - $\nu_j$ — the margin threshold chosen for class $j$. The source writes it `$\gamma_j$`.
> - $\hat L_{\nu_j,j}$ — the empirical fraction of class-$j$ examples whose margin is at most $\nu_j$.
> - $\hat{\mathfrak{R}}_j(\mathcal{F})$ — the empirical Rademacher complexity of the class-$j$ margin functions.
> - $\varepsilon_j$ — the low-order confidence term of class $j$.
> - $\delta$ — the failure probability of the bound.
> - $M$ — the largest absolute score of a scorer in $\mathcal{F}$ on the input space.
> - $C(\mathcal{F})$ — a complexity measure of the hypothesis class.

## Remarks

The proof applies a margin-based generalization bound separately to the $n_j$ examples of each class and averages the resulting classwise bounds over the $c$ classes. The bound is stated for the balanced test error; the classwise error $L_j$ is bounded by the $j$-th summand before averaging. The source's statement uses $k$ for the number of classes and writes the confidence term with $2c/\delta$; this note writes $c$ throughout.
