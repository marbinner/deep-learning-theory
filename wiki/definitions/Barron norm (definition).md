---
type: definition
kind: quantity
summary: The smallest cost of the probability distribution over single ReLU units that represents a function as an infinite-width two-layer network.
source: "[[e2021barron]]"
locator: "Section 2.1, Eq. (3)"
review: draft
---

Let the inputs lie in a domain $\mathcal{X}$ and let $\varphi$ be the ReLU activation. A continuous function $f : \mathcal{X} \to \mathbb{R}$ admits the representation

$$f(x) = \int a \, \varphi(w^\top x + c) \, \rho(\mathrm{d}a, \mathrm{d}w, \mathrm{d}c),$$

where $\rho$ is a probability distribution over the triples $(a, w, c)$ of an output weight, an input weight vector and a bias, when the integral is a continuum of the units of a two-layer network. The **Barron norm** of such a function is

$$\lVert f \rVert_{\mathrm{B}} = \inf_{\rho} \mathbb{E}_{\rho}\bigl[ \lvert a \rvert \bigl( \lVert w \rVert_1 + \lvert c \rvert \bigr) \bigr],$$

the infimum over the distributions that represent $f$. The **Barron space** is the set of continuous functions with finite Barron norm. It is the space for which the source proves direct and inverse approximation theorems for two-layer networks, with constants that do not depend on the input dimension; [[Barron space]] is the page about it.

The same norm is what bounds the path norm of a two-layer network: the network $\frac{1}{m}\sum_{j=1}^m a_j \varphi(w_j^\top x + c_j)$ has path norm $\frac{1}{m}\sum_{j=1}^m \lvert a_j \rvert (\lVert w_j \rVert_1 + \lvert c_j \rvert)$, the average of the quantity inside the expectation above.

> [!notation]
> - $\mathrm{B}$ — the Barron norm of $f$, written $\lVert f \rVert_{\mathrm{B}}$: the smallest expected value of $\lvert a \rvert (\lVert w \rVert_1 + \lvert c \rvert)$ over the distributions that represent the function.
> - $a$ — the output weight of one ReLU unit of the representing network.
> - $c$ — the bias of one ReLU unit of the representing network.
> - $\rho$ — a probability distribution over the triples $(a, w, c)$: the infinite-width two-layer network that represents the function.

```quote
For functions that admit the representation (1), we define its Barron norm: $$\|f\|_{\mathcal{B}_{p}}=\inf_{\rho}\big(\mathbb{E}_{\rho}[|a|^{p}(\|\bm{b}\|_{1}+|c|)^{p}]\big)^{1/p},\quad 1\leq p\leq+\infty.$$ [...] Barron spaces $\mathcal{B}_{p}$ are defined as the set of continuous functions that can be represented by (1) with finite Barron norm.
```

## Remarks

- The source writes the Barron norm as `\|f\|_{\mathcal{B}}` and the space as `\mathcal{B}`; here the symbol is $\lVert f \rVert_{\mathrm{B}}$, because $\mathcal{B}$ is the squared bias of a risk throughout this wiki. It writes the input weight vector as `\bm{b}`; here it is $w$, because $b$ is the bias vector of a layer.
- The source defines a family of norms for $1 \le p \le \infty$ and then shows that for the ReLU activation they all agree, so the note writes the case $p = 1$ (Proposition 1).
- This norm is not the spectral norm of Barron's original papers, which the source notes differs from it (Remark 1); a result quoted with this norm is not a result about that one.
- The source names the effort after Barron's analysis of two-layer networks, but the class itself is defined by the representation, not by the smoothness of the function.
