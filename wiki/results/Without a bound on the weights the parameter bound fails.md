---
type: result
summary: Without a polynomial bound on the parameters there is a three-layer network with one free parameter that fits three quarters of a random sample on the sphere and is smooth.
rigor: proved
kind: theorem
provenance: published
source: "[[bubeck2023universal]]"
locator: "Theorem 5"
assumes: ["[[Inputs uniform on the unit sphere]]", "[[Binary labels in plus or minus one]]"]
independent-of: [initialization, algorithm, objective]
quantity: ["[[Lipschitz constant]]"]
about: ["[[Law of robustness]]"]
review: draft
---

For every input dimension $d$ there is a continuous activation and a three-layer network $\Phi_a$ with one free parameter $a \in [-2^{2^d}, 2^{2^d}]$ such that:

- the network is $O(d^{3/2})$-Lipschitz in its input, with a constant that does not depend on $a$;
- the map from $a$ to the function $\Phi_a$ is one-Lipschitz;
- for $n \le 2^d/100$, given $n$ independent uniform points on the sphere and random labels in $\{-1,1\}$ ([[binary labels in plus or minus one]]), with probability $1-\mathrm{e}^{-\Omega(d)}$ over the sample some member of the family fits $3n/4$ of the labels exactly.

> [!notation]
> - $\Phi_a$ — the network of the construction, as a function of its input.
> - $a$ — the free parameter of the network: a real number in $[-2^{2^d}, 2^{2^d}]$.

```quote
For each $d\in\mathbb{Z}^{+}$ there is a continuous function $\sigma:\mathbb{R}\to\mathbb{R}$ and a sequence $(b_{\ell})_{\ell\leq 2^{2^{d}}}$ such that the following holds. The function $\Phi_{a}$ defined by [...] is always $O(d^{3/2})$-Lipschitz, and the parametrization $a\to\Phi_{a}$ is $1$-Lipschitz. Moreover for $n\leq\frac{2^{d}}{100}$, given i.i.d. uniform points $x_{1},\dots,x_{n}\in\mathbb{S}^{d-1}$ and random labels $y_{1},\dots,y_{n}\in\{-1,1\}$, with probability $1-e^{-\Omega(d)}$ there exists $\ell\in[2^{2^{d}}]$ such that $\Phi_{\ell}(x_{i})=y_{i}$ for at least $\frac{3n}{4}$ of the values $i\in[n]$.
```

## Proof

In the source, Appendix A. The sphere is cut into the slabs where one coordinate is tiny, which cover at most a tenth of it, and into the remaining regions of constant sign pattern, of which there are $2^d$. At least $3n/4$ of the $n \le 2^d/100$ points fall into distinct regions with probability $1-\mathrm{e}^{-\Omega(n)}$, so it is enough to realize every function from sign patterns to labels on those points. There are $2^{2^d}$ such functions; each is extended to a $O(d^{3/2})$-Lipschitz function on the sphere by the Kirszbraun theorem, represented exactly by a two-layer network whose activation depends on the function (the Kolmogorov-Arnold theorem), and the $2^{2^d}$ networks are then combined into one three-layer network whose last layer is selected by the single parameter $a$ through a hat function.

## Remarks

- The activation of the construction is built from the Kolmogorov-Arnold theorem and the source does not describe it explicitly; it writes that it would be interesting to give a similar construction with rectified linear units.
- The family has one parameter and a Lipschitz constant of order $d^{3/2}$, which is polynomial in the dimension, so it interpolates a constant fraction of a random sample with a number of parameters that does not grow with the sample. That is what a bound on the size of the parameters rules out, and this statement is why [[parameter lower bound for a smooth fit]] assumes one.
- The two are not in conflict: the parameter of this family ranges over an interval of length $2^{2^d}$, so its size is not polynomial in $n$ and $d$, and the condition of [[lipschitz parametrization by bounded parameters]] fails.
- The source also notes that in the most general case some restriction on the size of the parameters is necessary: a single real parameter can be used to encode all Lipschitz functions on a compact set by brute-force enumeration, and no tradeoff between the number of parameters and the Lipschitz constant survives that.
