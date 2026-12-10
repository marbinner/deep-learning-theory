---
type: definition
kind: quantity
summary: The expected maximum correlation of a class of functions with random ±1 labels on a sample; the data-dependent measure of how well a class can fit random signs.
source: "[[chen2020group]]"
locator: "Theorem 4"
review: draft
---

The **Rademacher complexity** of the loss class $L \circ \mathcal{P} = \{x \mapsto L(\theta, x) : \theta \in \mathcal{P}\}$ on $n$ examples is

$$\operatorname{Rad}_n(L \circ \mathcal{P}) = \mathbb{E} \sup_{\theta \in \mathcal{P}} \left| \frac{1}{n} \sum_{i=1}^{n} \varepsilon_i L(\theta, X_i) \right| ,$$

where the $\varepsilon_i$ are independent and uniform on $\{-1, +1\}$, independent of the data $\{X_i\}_{i=1}^n$, and the expectation is over both the signs and the data. The **empirical Rademacher complexity** is the same quantity with the expectation over the data left out.

```quote
where $\mathcal{R}_{n}(L\circ\Theta)$ and $\mathcal{R}_{n}(\bar{L}\circ\Theta)$ are the Rademacher complexity of the original loss class and the augmented loss class, repectively, defined as [...] where the expectation is taken over both $\{\varepsilon_{i}\}_{1}^{n}$ and $\{X_{i}\}_{1}^{n}$.
```

> [!notation]
> - $\varepsilon_i$ — an independent uniform random sign, $\pm 1$ with probability $1/2$ each; the source writes it `$\varepsilon_i$`.
> - $\mathcal{P}$ — the parameter space; the source writes `$\Theta$` for it, which this wiki reserves for the neural tangent kernel.

## Remarks

- The quantity measures the ability of the class to fit random signs: a class that can correlate with every random labelling has a large Rademacher complexity, and one that cannot has a small one. [[zhang2017understanding]] write of the empirical Rademacher complexity that it "measures ability of H to fit random ± 1 binary label assignments".
- [[bartlett2017spectrally]] define the empirical Rademacher complexity of a class of functions on a sample as the expected maximum of the average of the functions against the random signs, with the expectation over the signs; the generalization bound of that paper is stated with the expectation over the sample as well.
- [[zhang2017understanding]] observe that the definition closely resembles their randomization test: they expect that a network that fits random labels perfectly has empirical Rademacher complexity near its trivial upper bound, so the bound built on the complexity is vacuous for it.