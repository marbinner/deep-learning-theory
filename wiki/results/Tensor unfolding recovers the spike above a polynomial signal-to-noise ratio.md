---
type: result
summary: "Tensor unfolding recovers the planted tensor of a spiked tensor model once the signal-to-noise ratio exceeds a constant times the dimension to the power (ceil(k/2) - 1)/2."
rigor: proved
kind: theorem
provenance: published
source: "[[montanari2014statistical]]"
locator: "Theorem 4"
models: ["[[Tensor PCA]]"]
assumes: ["[[Spiked tensor model]]", "[[Tensor unfolding]]"]
uses: ["[[Spike recovery loss]]"]
quantity: ["[[Spike recovery loss]]"]
independent-of: [target, architecture, initialization, objective, regime]
review: draft
---

Let $T$ be an observation of a [[Spiked tensor model]] of order $k$, let $\hat w$ be the top right singular vector of the matricization $\operatorname{Mat}_q(T)$ of [[Tensor unfolding]] with $q = \lceil k/2 \rceil$, and let $\gamma = (\lceil k/2 \rceil - 1)/2$. There is a constant $C$ that depends on $k$ only such that, if

$$\beta \ge 5\sqrt{k}\, d^{\gamma} ,$$

then with probability at least $1 - d^{-2}$

$$\operatorname{Loss}\bigl( \hat w , \operatorname{vec}\bigl( (v^\star)^{\otimes \lfloor k/2 \rfloor} \bigr) \bigr) \le \frac{C\, k\, d^{2\gamma}}{\beta^{2}} ,$$

where $\operatorname{Loss}$ is the [[Spike recovery loss]]. The bound on the loss is therefore a constant that depends on the order at the threshold, and it tends to zero as the ratio grows. The required signal-to-noise ratio grows as a power of the dimension: $d^{1/2}$ for $k = 3$ and $k = 4$, and $d^{(k-2)/4}$ for even $k$ from four on.

```quote
Letting $\mathbf{w}=\mathbf{w}(\mathbf{X})$ denote the top right singular vector of ${\sf Mat}(\mathbf{X})$, we have the following, for some universal constant $C=C_{k}>0$, and $b\equiv(1/2)(\lceil k/2\rceil-1)$. [...] If $\beta\geq 5\,k^{1/2}\,n^{b}$ then, with probability at least $1-n^{-2}$, we have
```

> [!notation]
> - $\hat w$ — the top right singular vector of the matricization of the observed tensor, a unit vector.
> - $\operatorname{vec}$ — the vectorization of a tensor into a column vector.
> - $C$ — a universal constant that depends on the order $k$ only.
> - $\gamma$ — the exponent of the dimension at which tensor unfolding succeeds, $\gamma = (\lceil k/2 \rceil - 1)/2$.

## Proof

The source proves it in Section 3.1. The matricization of the observation is a rank-one matrix $\beta$ times the outer product of the vectorizations of $(v^\star)^{\otimes\lfloor k/2\rfloor}$ and $(v^\star)^{\otimes\lceil k/2\rceil}$, plus the matricized noise. Lemma 3.1 bounds the operator norm of the matricized noise by $(5/2)\sqrt{k}\,d^{\gamma}$ with probability at least $1 - d^{-2}$, and Wedin's perturbation theorem then bounds the distance between the top singular vector and the vectorization of $(v^\star)^{\otimes\lceil k/2\rceil}$ by the noise over the signal.

## Remarks

- The source writes the dimension `n`, the observed tensor `X`, the planted vector `v_0`, the top right singular vector `w` and the constant `C_k`; this note writes $d$, $T$, $v^\star$, $\hat w$, $C$ and $\gamma$.
- The bound is on the vectorized planted tensor of order $\lfloor k/2 \rfloor$: the top right singular vector lies in $\mathbb{R}^{d^{\lfloor k/2\rfloor}}$ and estimates $\operatorname{vec}((v^\star)^{\otimes\lfloor k/2\rfloor})$, which for $k = 3$ is $v^\star$ itself in $\mathbb{R}^d$. For orders from four on, the source's recursive unfolding takes a second matricization to obtain an estimate of $v^\star$, and proves that it converges for even $k$ under asymmetric noise (Theorem 5).
- The threshold $d^{\gamma}$ with $\gamma = (\lceil k/2 \rceil - 1)/2$ is what the proof gives; the source argues heuristically that the sharp threshold of unfolding is $d^{(k-2)/4}$, which is smaller by a factor $d^{1/4}$ when $k$ is odd, and states this as a conjecture.
- The source's constant $C$ is not made explicit.
