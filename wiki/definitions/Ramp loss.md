---
type: definition
kind: object
aliases: [Ramp loss at a margin, Margin-thresholded hinge loss]
summary: The loss of one example that is one when the example is wrong by more than a threshold, falls linearly to zero as the margin rises to it, and is zero on every correct example.
source: "[[bartlett2017spectrally]]"
locator: "Section 3.1"
review: draft
---

Let $u$ be the [[Margin (definition)|margin]] of a training example, in the binary case $u = y\, w^\top x$ for a label $y \in \{-1, 1\}$ and a [[Linear predictor|linear predictor]] $w^\top x$, and let $s > 0$ be a threshold. The **ramp loss** at that threshold is the source's loss read on the margin, $g_s(u) = \ell_s(-u)$:

$$g_s(u) = \begin{cases} 1 & u < 0, \\ 1 - u/s & 0 \le u \le s, \\ 0 & u > s . \end{cases}$$

It is one on every example that is wrong, falls linearly to zero as the margin rises from zero to the threshold, and is zero on every example correct by more than the threshold. The **ramp risk** of a predictor is its expected value on a new example, and its average on the training sample is the **empirical ramp risk**.

```quote
and define the ramp loss $\ell_{\gamma}\mathrel{\mathop{\ordinarycolon}}\mathbb{R}\to\mathbb{R}^{+}$ as

$$\ell_{\gamma}(r)\mathrel{\mathop{\ordinarycolon}}=\begin{cases}0&r<-\gamma,\\ 1+r/\gamma&r\in[-\gamma,0],\\ 1&r>0,\end{cases}$$

and ramp risk as $\displaystyle\mathcal{R}_{\gamma}(f)\mathrel{\mathop{\ordinarycolon}}=\mathbb{E}(\ell_{\gamma}(-\mathcal{M}(f(x),y)))$.
```

> [!notation]
> - $s$ — the threshold of the ramp loss: a positive number, the margin above which the loss is zero and below which it grows to one as the margin falls to zero or below. The source writes this threshold `$\gamma$`.
> - $g_s$ — the ramp loss at the threshold $s$: one on the examples that are wrong, falling linearly to zero on those whose margin lies between zero and the threshold. The source writes its loss `$\ell_{\gamma}$` on the negative margin and composes it with the margin itself here; this wiki reserves `$\ell$` for the loss on one example in general, so the ramp loss keeps the letter `g` of its name.

## Remarks

- The source states the loss on the negative margin, its argument `r = -M` where `M` is the margin operator, with the three cases `0` for `r < -gamma`, `1 + r/gamma` for `r` in `[-gamma, 0]` and `1` for `r > 0`, and composes it with the margin operator's negative in the risk. Read on the margin `u = M` itself, `g_s(u) = ell_s(-u)`: it is $1$ for $u < 0$ (the example is wrong), $1 - u/s$ for $0 \le u \le s$, and $0$ for $u > s$ (the example is correct by more than the threshold). The order of the three cases here is the margin's own, so that a positive argument is a correct prediction, the reverse of the source's argument.
- The ramp loss is the [[Linear hinge loss]] taken at the threshold $s$ instead of at zero, and capped at one: the hinge loss grows without bound on an example that is wrong by any amount, and the ramp loss does not. That is why the Rademacher complexity of the class of ramp losses is the complexity of a class of functions bounded in $[0, 1]$, which is what makes the bound of [[A margin bound controls the error of a linear predictor by the fraction of the training examples it gets wrong with a small margin]] a bound on the error and not on a surrogate: the ramp risk upper bounds the probability of a misclassification, and the empirical ramp risk the fraction of the training examples misclassified.
- The threshold is a free parameter of the bound, chosen after the classifier is known: a bound at one threshold says nothing about a classifier whose margins straddle it.
