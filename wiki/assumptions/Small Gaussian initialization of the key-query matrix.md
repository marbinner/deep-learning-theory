---
type: assumption
summary: The entries of the key-query matrix of an attention layer start as independent centred Gaussians with a standard deviation below a bound set by the token norms, the dimension and the step size.
axis: initialization
source: "[[vasudeva2024implicit]]"
locator: "Lemma 2"
review: draft
---

The entries of the key-query matrix $W$ are drawn independently from a centred Gaussian with standard deviation $\sigma_0$, and $\sigma_0$ is small: below a bound that falls with the token norms and the dimension, and with the inverse of the step size. With high probability, the softmax then gives the optimal token of every sequence a weight that is at least a constant fraction of $1/T$ at the start.

> [!notation]
> - $\sigma_0$ — the standard deviation of the entries of the key-query matrix at initialization.
> - $T$ — the length of each input sequence.

```quote
Let $w_{u,v}^{0}\sim\mathcal{N}(0,\sigma_{0}^{2})$ for all $u,v\in[d]$, with the initialization scale [...] for some $k>1$, and absolute constant $C^{\prime}>0$. Further, if $d\geq\log(2/\delta)$ for any $\delta\in(0,1)$, then with probability at least $1-\delta$, we have $\varphi_{i,\texttt{opt}_{i}}^{0}\geq\frac{1}{k\mathrm{T}}$ for every $i\in[n]$.
```

## Remarks

The bound of the source is `σ_0 ≤ B^{-2} d^{-1/2} min( log((kT−1)/(T−1)) / C', η d^{-1/2} / (8Λ) )`, where `B` bounds the token norms, `Λ` is a constant of the data, `k > 1` is free and `C'` is an absolute constant. The condition fixes the scale of the start, not its direction: the results that use it hold from any direction.
