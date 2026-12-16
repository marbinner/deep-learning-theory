---
type: definition
kind: quantity
summary: The probability that a classifier misclassifies a new example drawn from the balanced test distribution that weights every class equally.
source: "[[cao2019learning]]"
locator: "Section 3.1"
review: draft
---

For a scorer $f:\mathcal{X}\to\mathbb{R}^{c}$ with $c$ logits, the **balanced test error** is the zero-one error under the [[Balanced test distribution]]:

$$L_{\mathrm{bal}}[f]=\mathbb{P}_{(x,y)\sim\mathcal{P}_{\mathrm{bal}}}\left[f(x)_y<\max_{j\ne y}f(x)_j\right].$$

```quote
For a model $f:\mathbb{R}^{d}\rightarrow\mathbb{R}^{k}$ that outputs $k$ logits, we use $L_{\textup{bal}}[f]$ to denote the standard 0-1 test error on the balanced data distribution:

$\displaystyle L_{\textup{bal}}[f]=\Pr_{(x,y)\sim\mathcal{P}_{\textup{bal}}}[f(x)_{y}<\max_{\ell\neq y}f(x)_{\ell}]$
```

> [!notation]
> - $c$ — the number of classes.
> - $L_{\mathrm{bal}}$ — the balanced test error of the scorer. The source writes it `$L_{\textup{bal}}[f]$`.
> - $\mathcal{P}_{\mathrm{bal}}$ — the balanced test distribution. The source writes it `$\mathcal{P}_{\textup{bal}}$`.

## Remarks

The source also defines the classwise error $L_j$ on the class-conditional distribution $\mathcal{P}_j$; the balanced error is the average of the classwise errors. This note uses $j$ as the alternative class index where the source writes `\ell`.
