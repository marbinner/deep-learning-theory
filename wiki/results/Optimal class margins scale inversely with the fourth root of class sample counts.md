---
type: result
summary: For binary classification with a fixed total margin budget, shifting the bias to give each class a margin proportional to the inverse fourth root of its sample count attains the best balanced-error bound.
rigor: proved
kind: theorem
provenance: published
source: "[[cao2019learning]]"
locator: "Theorem 3"
assumes: ["[[Separable training set with a total margin budget]]", "[[Balanced test distribution]]", "[[Class-conditional distributions unchanged between training and test]]"]
uses: ["[[Classwise margin bound for imbalanced classification]]"]
independent-of: [target, initialization, objective, algorithm]
quantity: ["[[Balanced test error]]"]
about: ["[[Margins under class imbalance]]"]
review: draft
---

For binary classification with classes $1$ and $2$ and sample counts $n_1,n_2$, suppose the hypothesis class $\mathcal{F}=\{f+b\}$ of neural networks with a bias term satisfies the Rademacher bound of [[Classwise margin bound for imbalanced classification]] and some classifier achieves positive class margins summing to a fixed budget $\beta$. Then there is a classifier $f_{\mathrm{opt}}\in\mathcal{F}$, obtained by shifting the bias, with class margins

$$\gamma_1^\star=\frac{\beta n_2^{1/4}}{n_1^{1/4}+n_2^{1/4}},\qquad \gamma_2^\star=\frac{\beta n_1^{1/4}}{n_1^{1/4}+n_2^{1/4}},$$

which attains the optimal guarantee among splits of the budget: with probability at least $1-\delta$,

$$L_{\mathrm{bal}}[f_{\mathrm{opt}}]\le\min_{\gamma_1+\gamma_2=\beta}\left(\frac{2}{\gamma_1}\sqrt{\frac{C(\mathcal{F})}{n_1}}+\frac{2}{\gamma_2}\sqrt{\frac{C(\mathcal{F})}{n_2}}\right)+\varepsilon_1(\gamma_1^\star)+\varepsilon_2(\gamma_2^\star).$$

Thus the class with fewer training examples receives the larger margin: its optimal margin scales as $n_j^{-1/4}$.

```quote
#### Theorem 3 .

For binary classification, let $\mathcal{F}$ be a hypothesis class of neural networks with a bias term, i.e. $\mathcal{F}=\{f+b\}$ where $f$ is a neural net function and $b\in\mathbb{R}^{2}$ is a bias, with Rademacher complexity upper bound $\hat{\mathfrak{R}}_{j}(\mathcal{F})\leq\sqrt{\frac{\textup{C}(\mathcal{F})}{n_{j}}}$. Suppose some classifier $f\in\mathcal{F}$ can achieve a total sum of margins $\gamma_{1}^{\prime}+\gamma_{2}^{\prime}=\beta$ with $\gamma_{1}^{\prime},\gamma_{2}^{\prime}>0$. Then there exists a classifier $f^{\star}\in\mathcal{F}$ with margins

$\displaystyle\gamma_{1}^{\star}=\frac{\beta n_{2}^{1/4}}{n_{1}^{1/4}+n_{2}^{1/4}}~~,\gamma_{2}^{\star}=\frac{\beta n_{1}^{1/4}}{n_{1}^{1/4}+n_{2}^{1/4}}$

which with probability $1-\delta$ obtains the optimal generalization guarantees for Theorem 2:

$\displaystyle L_{\textup{bal}}[f^{\star}]\leq\min_{\gamma_{1}+\gamma_{2}=\beta}\left(\frac{2}{\gamma_{1}}\sqrt{\frac{\textup{C}(\mathcal{F})}{n_{1}}}+\frac{2}{\gamma_{2}}\sqrt{\frac{\textup{C}(\mathcal{F})}{n_{2}}}\right)+\epsilon(\gamma^{\star}_{1})+\epsilon(\gamma^{\star}_{2})$
```

## Remarks

The source obtains the result by observing that adding a bias term shifts the two class margins in opposite directions while preserving their sum. The result is stated for two classes and a separable training set; for more classes the source proposes a loss with class margins proportional to $n_j^{-1/4}$ and normalizes the largest margin, rather than proving an optimal multi-class split. In Section 3.1 the source also notes that a faster rate of order $1/n_j$ would change the optimal scaling to $n_j^{-1/3}$. The note writes the shifted classifier as $f_{\mathrm{opt}}$ because the wiki reserves $f^\star$ for the target function.
