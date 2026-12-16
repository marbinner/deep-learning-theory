---
type: result
summary: "In the order-k spiked tensor model with a Rademacher spike prior, the degree-D low-degree likelihood ratio stays bounded below a rate in d and D and diverges above a larger multiple of it."
rigor: proved
kind: theorem
provenance: published
source: "[[kunisky2020notes]]"
locator: "Theorem 3.3"
assumes: ["[[Additive Gaussian noise model]]", "[[Rademacher spike prior in a spiked tensor model]]", "[[Dimension tending to infinity]]"]
uses: ["[[Low-degree likelihood ratio]]"]
independent-of: [target, architecture, initialization, objective, algorithm]
shows: []
quantity: []
models: ["[[Tensor PCA]]"]
architectures: []
review: draft
---

Fix an order $k\ge 2$ and a dimension $d$, and consider the [[Additive Gaussian noise model]] with the [[Rademacher spike prior in a spiked tensor model|Rademacher spiked tensor signal]] $\Xi=\beta\,v^{\otimes k}$. Let $D=D(d)$ and $\beta=\beta(d)$ be sequences, and let $0<\alpha_k<\gamma_k$ be constants that depend only on $k$. Then, as $d\to\infty$ with $k$ fixed:

- (i) if $\beta\le \alpha_k\,d^{-k/4}D^{(2-k)/4}$ for all sufficiently large $d$, then $\lVert\Lambda^{\le D}\rVert_{L^2(\nu)}=O(1)$;
- (ii) if $\beta\ge \gamma_k\,d^{-k/4}D^{(2-k)/4}$ and $D\le\frac{2}{k}d$ for all sufficiently large $d$, and $D=\omega(1)$, then $\lVert\Lambda^{\le D}\rVert_{L^2(\nu)}=\omega(1)$.

```quote
#### Theorem 3.3 .

Consider the order-$p$ spiked tensor model with $\bm{x}$ drawn from the Rademacher prior, $x_{i}\sim\mathsf{Unif}(\{\pm 1\})$ i.i.d. for $i\in[n]$. Fix sequences $D=D(n)$ and $\lambda=\lambda(n)$. For constants $0<A_{p}<B_{p}$ depending only on $p$, we have the following.1010
10

Concretely, one may take $A_{p}=\frac{1}{\sqrt{2}}p^{-p/4-1/2}$ and $B_{p}=\sqrt{2}e^{p/2}p^{-p/4}$.

- (i)

If $\lambda\leq A_{p}\,n^{-p/4}D^{(2-p)/4}$ for all sufficiently large $n$, then $\|L_{n}^{\leq D}\|=O(1)$.

- (ii)

If $\lambda\geq B_{p}\,n^{-p/4}D^{(2-p)/4}$ and $D\leq\frac{2}{p}n$ for all sufficiently large $n$, and $D=\omega(1)$, then $\|L_{n}^{\leq D}\|=\omega(1)$.

(Here we are considering the limit $n\to\infty$ with $p$ held fixed, so $O(1)$ and $\omega(1)$ may hide constants depending on $p$.)
```

> [!notation]
> - $\alpha_k$ — the constant in the upper bound, depending only on the order $k$.
> - $\gamma_k$ — the constant in the lower bound, depending only on the order $k$, with $\gamma_k>\alpha_k$.
> - $\omega$ — the order-of-growth symbol: a quantity that grows faster than any constant.

## Proof

The source applies Theorem 2.6 to the Rademacher prior. For part (i) it bounds the moments of the inner product of two independent Rademacher spikes by a subgaussian moment bound and sums the resulting geometric series. For part (ii) it lower bounds the norm by one term of the sum, counting the terms in which each coordinate appears either 0 or 2 times (Section 3.1.1 and Section 3.1.2 of [[kunisky2020notes]]).

## Remarks

- The source writes the order as `p`, the dimension as `n`, the signal-to-noise parameter as `\lambda`, and the constants as `A_p` and `B_p`; this note writes $k$, $d$, $\beta$, $\alpha_k$ and $\gamma_k$, because $p$ is the number of parameters, $n$ the number of training examples and $\lambda$ a penalty strength in this wiki.
- The source notes that the model with independent noise entries is equivalent to the symmetric-noise spiked tensor model (Appendix A.2), and says the prediction agrees with known polynomial-time and subexponential algorithms and sum-of-squares lower bounds (Section 3.1).
