---
type: assumption
summary: A function whose absolute value is bounded by an exponential of the square of the norm of its argument, so that it is integrable against every Gaussian measure.
axis: architecture
source: "[[yang2019tensor]]"
locator: "Definition 5.3"
review: draft
---

A function $\varphi:\mathbb{R}^{r}\to\mathbb{R}$ is **controlled** when $|\varphi(x)|$ is bounded by a function of the form $\exp(C\lVert x\rVert^{2-\varepsilon}+c)$ for some constants $C, c, \varepsilon > 0$, uniformly in $x$. The function may grow faster than exponentially and need not be smooth.

```quote
We say a function $\phi:\mathbb{R}^{k}\to\mathbb{R}$ is controlled if $|\phi(x)|$ is bounded by a function of the form $e^{C\|x\|^{2-\epsilon}+c}$ with $C,c,\epsilon>0$ [...] Controlled functions can explode faster than exponential but are still $L^{1}$ and $L^{2}$-integrable against Gaussian measures. Additionally, there is no constraint on the smoothness of $\phi$ here.
```

> [!notation]
> - $r$ — the number of arguments of the function; the source writes `k`, which is an index throughout the wiki.
> - $C$, $c$, $\varepsilon$ — the positive constants in the bound.

## Remarks

- The condition is what makes an expectation of the function against a Gaussian finite. It is the hypothesis of the [[The Netsor Master Theorem]] and of the corollaries drawn from it.
- The source writes the bound with `e` for the exponential and `\|x\|` for the norm; this note writes $\exp$ and $\lVert x\rVert$.
