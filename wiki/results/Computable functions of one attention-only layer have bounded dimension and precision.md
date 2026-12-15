---
type: result
summary: "If a one-layer attention-only Boolean-computation model computes a function at all, it computes it with embedding dimension and rational bit-length bounded by the discrete data of the task."
rigor: proved
kind: theorem
provenance: published
source: "[[rajaraman2026head]]"
locator: "Theorems 3 and 4"
assumes: ["[[One-layer attention-only Boolean computation]]"]
independent-of: [data, initialization, objective, algorithm]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

Under [[One-layer attention-only Boolean computation|one-layer attention-only Boolean computation]] with $J$ heads, `L` output labels, an output alphabet of size $q$ and $N$ input bits: every Boolean function the model computes at all is computed with embedding dimension and precision bounded by the discrete data of the task. Theorem 3 bounds the least embedding dimension by the rank of the model's cross-Gram matrix and by $\min\{J\texttt{L},\,qN\}+1$; for binary output, where the source has $q=\texttt{L}=2$, the bound is $\min\{2J,\,qN\}+1$. Theorem 4 bounds the rational weights of some realization by bit-length $O(J\log(N+1))\cdot(J+1)^{O(n_{\mathrm{var}})}$ in the number of variables $n_{\mathrm{var}}=O(J\texttt{L}qN)$, a bound the source writes as equal to $2^{O(n_{\mathrm{var}}\log(J+1))}$; for a Boolean function the source counts $\texttt{L}=2$ and $q=2$ and writes the count as $O(JN)$. Neither continuous resource — dimension nor precision — can be traded for heads: a head budget cannot be beaten by a wider or more precise realization of the same function.

```quote
Every realization has $d\geq\operatorname{rank}(M)$, and any prescribed cross-Gram matrix $M$ is realizable in dimension $r+1$, where $r=\operatorname{rank}(M)$. [...] Hence the least embedding dimension computing $f$ satisfies [...] and in particular $d^{\star}(f)\leq\min\{kL,\,qN\}+1$; for binary output, $d^{\star}\leq\min\{2k,\,qN\}+1$. [...] If $f$ is computable at all, then it is computable by a one-layer $k$-head attention-only transformer whose embedding table and weight matrices are rational and have bit-length

$$\widehat{\beta}\ \leq\ O\bigl(k\log(N+1)\bigr)\cdot(k+1)^{O(n_{\mathrm{var}})}\ =\ 2^{\,O(n_{\mathrm{var}}\log(k+1))},\qquad n_{\mathrm{var}}=O(kL\,qN).$$
```

> [!notation]
> - $J$ — the number of heads of the layer; the source writes it `k`, which this wiki gives to a further index or a count.
> - $N$ — the number of input bits; the source writes it `n`, which this wiki gives to the number of training examples.
> - $q$ — the size of the output alphabet; the source writes it `q`, as this wiki does.
> - $n_{\mathrm{var}}$ — the number of auxiliary variables after clearing the softmax denominators; the source writes it `n_{\mathrm{var}}`.

## Remarks

- The bound charges the model only for heads: the two continuous resources provably collapse to the discrete data of the task, which is what makes the head count a standalone complexity measure.
- The source's Remark 5 sharpens the dimension bound to $\min\{J\texttt{L},\,q+N\}+1$ for additively realizable functions; the precision theorem keeps the general variable count.