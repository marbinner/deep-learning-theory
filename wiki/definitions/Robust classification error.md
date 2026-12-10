---
type: definition
kind: quantity
summary: The probability that a classifier misclassifies some input within the allowed perturbation of a fresh example, and the same probability without an adversary.
source: "[[schmidt2018adversarially]]"
locator: "Definition 3"
review: draft
---

Let $\mathcal{D}$ be a distribution on $\mathbb{R}^d \times \{\pm 1\}$ with binary labels, let $f$ be a classifier, and let $\mathcal{S}(x)$ be the [[Adversarial perturbation|set of allowed perturbations]] around the input $x$. The **robust classification error** of $f$ is the probability that some input within the allowed perturbation of a fresh example is misclassified,

$$\beta = \mathbb{P}_{(x,y)\sim\mathcal{D}}\bigl[\exists\, x' \in \mathcal{S}(x) : f(x') \neq y\bigr].$$

The same probability without the adversary, $\beta_{\mathrm{std}} = \mathbb{P}_{(x,y)\sim\mathcal{D}}[f(x)\neq y]$, is the **standard classification error**. Robust accuracy and standard accuracy are one minus these.

> [!notation]
> - $\beta$ — the robust classification error: the probability that the classifier errs on some input within the allowed perturbation of a fresh example.
> - $\beta_{\mathrm{std}}$ — the standard classification error: the probability that the classifier errs on a fresh example without an adversary.

```quote
Let $\mathcal{P}:\mathbb{R}^{d}\times\{\pm 1\}\rightarrow\mathbb{R}$ be a distribution and let $\mathcal{B}:\mathbb{R}^{d}\rightarrow\mathscr{P}(\mathbb{R}^{d})$ be a perturbation set. [...] Then the $\mathcal{B}$-robust classification error $\beta$ of a classifier $f:\mathbb{R}^{d}\rightarrow\{\pm 1\}$ is defined as $\beta=\mathbb{P}_{(x,y)\sim\mathcal{P}}\left[\,\exists\,x^{\prime}\in\mathcal{B}(x)\,:\>f(x^{\prime})\neq y\right]$.
```

## Remarks

- The source writes the distribution as `\mathcal{P}`, the perturbation set as `\mathcal{B}` and the labels as $\{\pm 1\}$; this note writes $\mathcal{D}$ and $\mathcal{S}$, the wiki's letters for the data distribution and the perturbation set ([[Notation for data and models]]).
- The source's classification error, without an adversary, is the quantity of [[Classification error]]; this note calls it the standard classification error so that the two sit side by side. That note declares its own letter, and the two notes are not used together on a page.
- The error is defined for a perturbation set, not for a norm: it becomes the $\ell_\infty^\varepsilon$-robust error of the source when $\mathcal{S}(x)$ is the $\ell_\infty$ ball of radius $\varepsilon$ around $x$. The perturbation set belongs to the data: it says which changes of an input are allowed, and the notes on robust classification in this wiki fix it at the $\ell_\infty$ ball.
