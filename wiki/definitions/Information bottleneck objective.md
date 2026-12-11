---
type: definition
kind: quantity
summary: The rate of a representation of an input less a positive multiple of the information it carries about the label, the objective whose minimum gives the information bottleneck trade-off.
uses: ["[[Mutual information]]"]
source: "[[tishby1999information]]"
locator: "Section 3.1, Eq. (15)"
review: draft
---

Let $A$ be the input random variable, $Y$ the label, and $Z$ a representation that is a stochastic function of the input, so that $Y \to A \to Z$ is a Markov chain. For a trade-off parameter $\beta > 0$, the **information bottleneck objective** is the functional

$$J_{\mathrm{IB}}[\kappa] = \mathrm{I}(A;Z) - \beta \, \mathrm{I}(Z;Y),$$

where $\kappa(z \mid a)$ is the conditional distribution of the representation given the input, and $\mathrm{I}$ is [[Mutual information|mutual information]]. It is minimized over $\kappa$. The first term is the rate, the information the representation keeps about the input; the second is the relevant information, the information it keeps about the label.

```quote
We can find the optimal assignment by minimizing the functional $${\cal L}[p({\tilde{x}}|x)]=I({\tilde{X}};{X})-\beta I({\tilde{X}};{Y}),$$ [...] where $\beta$ is the Lagrange multiplier attached to the constrained meaningful information, while maintaining the normalization of the mapping $p({\tilde{x}}|x)$ for every $x$. At $\beta=0$ our quantization is the most sketchy possible—everything is assigned to a single point—while as $\beta\rightarrow\infty$ we are pushed toward arbitrarily detailed quantization. By varying the (only) parameter $\beta$ one can explore the tradeoff between the preserved meaningful information and compression at various resolutions.
```

> [!notation]
> - $A$ — the input random variable, with values in the input space $\mathcal{X}$.
> - $Y$ — the label random variable, with values in the label space $\mathcal{Y}$.
> - $Z$, $z$ — the representation random variable and a value it takes.
> - $\beta$ — the trade-off parameter of the information bottleneck objective, positive.
> - $J_{\mathrm{IB}}$ — the information bottleneck objective, a functional of the conditional distribution of the representation given the input.
> - $\kappa(z \mid a)$ — the conditional distribution of the representation given the input.

## Remarks

- The source writes the input `X`, the label `Y`, the representation `\hat{X}` and the objective `\cal L`; here they are $A$, $Y$, $Z$ and $J_{\mathrm{IB}}$, because $X$ is the design matrix and $\mathcal{L}$ the training objective throughout the wiki. The source's `\beta` is kept.
- The source states the objective with the rate first and the relevant information second, as above. Other papers write it as $\mathrm{I}(Z;Y) - \beta\,\mathrm{I}(A;Z)$ and maximize it; the two differ by a sign and the meaning of $\beta$.
- The objective is a quantity of the representation, not a part of a setup, so this note has no `axis`.
- The Markov chain is what makes the objective meaningful: a representation that also saw the label could carry $\mathrm{I}(Z;Y)$ without compressing the input.