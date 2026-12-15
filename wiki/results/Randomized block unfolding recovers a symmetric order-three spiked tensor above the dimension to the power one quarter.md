---
type: result
summary: "In the symmetric order-three spiked tensor model, a randomized block modification of tensor unfolding recovers the planted vector once the signal-to-noise ratio exceeds a constant times the dimension to the power one quarter."
rigor: proved
kind: theorem
provenance: published
source: "[[hopkins2015tensor]]"
locator: "Theorem 5.17"
models: ["[[Tensor PCA]]"]
assumes: ["[[Spiked tensor model]]", "[[Randomized block unfolding]]", "[[Dimension tending to infinity]]"]
uses: ["[[Spike recovery loss]]"]
quantity: ["[[Spike recovery loss]]"]
independent-of: [target, architecture, initialization, objective]
supports: ["[[Tensor unfolding succeeds exactly above the dimension to the power (k minus 2) over 4]]"]
review: draft
---

Let $T = \beta\, (v^\star)^{\otimes 3} + Z$ be a [[Spiked tensor model|spiked tensor]] of order $3$ in dimension $d$, with symmetric Gaussian noise $Z$. The entries of $Z$ with distinct indices have variance $1/(2d)$, while the source's symmetric Gaussian noise tensor has unit-variance entries and Algorithm 5.14 centers its Gram matrices with the term $n^2/9$ that matches that normalization. Apply [[Randomized block unfolding]] to the normalized observation $\sqrt{2d}\,T$, whose noise has unit variance, and let $\hat v$ be its estimate; equivalently, scale the centering term to $d/18$ and apply the procedure directly to $T$. Fix a small $\varepsilon > 0$; in the source, $\varepsilon \ge \log d / \sqrt{d}$. If

$$\beta \ge C\, \frac{d^{1/4}}{\varepsilon}$$

for an absolute constant $C$, then with high probability, as the [[Dimension tending to infinity|dimension tends to infinity]],

$$\langle \hat v, v^\star \rangle \ge 1 - O(\varepsilon),$$

so the [[Spike recovery loss]] is at most $O(\varepsilon)$. In the source's unit-variance normalization the signal-to-noise ratio is $\tau = \sqrt{2d}\,\beta$ and the threshold is $\tau \ge d^{3/4}/\varepsilon$. The algorithm runs in time $\tilde O(d^3 \log(1/\varepsilon))$.

```quote
The resulting algorithm is not precisely identical to the tensor unfolding algorithm investigated by Montanari and Richard, but is based on tensor unfolding with only superficial modifications. [...] For $\tau\geqslant n^{3/4}/\varepsilon$, with high probability, Algorithm 5.14 recovers a vector $v$ with $\langle v,v_{0}\rangle\geqslant 1-O(\varepsilon)$ when $\mathbf{A}$ is a symmetric Gaussian noise tensor (as in Problem 1.3) and $\varepsilon\geqslant\log(n)/\sqrt{n}$.
```

> [!notation]
> - $\varepsilon$ — a positive accuracy parameter; the source requires $\varepsilon \ge \log d/\sqrt d$.
> - $C$ — a constant independent of $d$ and $\varepsilon$.
> - $\tau$ — the source's signal-to-noise ratio in the unit-variance normalization, related to $\beta$ by $\tau = \sqrt{2d}\,\beta$.

## Proof

The source proves Theorem 5.17 in Section 5.5. After the random rotation, each of the three restricted unfolding Gram matrices, with its centering term removed, is a rank-one matrix along the restricted rotated signal of norm of order the squared signal strength, plus an error of size $O(\varepsilon)$ times that strength; its leading eigenvector therefore aligns with the restricted rotated signal. The three vectors are orthogonal across the parts, and their normalized sum rotated back has inner product at least $1-O(\varepsilon)$ with $v^\star$.

## Remarks

- This settles the conjectured scaling $\beta \gtrsim d^{(k-2)/4}$ for the example $k = 3$ of [[Tensor unfolding succeeds exactly above the dimension to the power (k minus 2) over 4]] under the symmetric noise of the [[Spiked tensor model]], but for the randomized block modification of [[Tensor unfolding]] defined in [[Randomized block unfolding]], not for the plain squarest unfolding. The source says the algorithm is "not precisely identical" to the algorithm of [[montanari2014statistical]]. It therefore supports the conjecture rather than implying it as stated.
- The theorem proves success above the threshold, not failure below it; the lower-bound half of the conjecture's "if and only if" is not proved here. The source's lower bound concerns the degree-four sum-of-squares relaxation, not unfolding.
- For order $3$ under asymmetric noise, and for every odd order under asymmetric noise, the same rate is attained by tensor-unfolding algorithms, and [[Every unfolding of an asymmetric spiked tensor detects the signal exactly above the dimension to the power (k minus 2) over 4]] gives the exact threshold there. For symmetric noise of even order, [[Square unfolding of a symmetric spiked tensor of even order detects the signal exactly above the dimension to the power (k minus 2) over 4]] gives the exact threshold for the lifted signal.
- The higher-order symmetric case remains open: Theorem 7.2 of [[hopkins2015tensor]] treats odd orders only under independent (asymmetric) noise, and the source's Section 7 says the symmetric higher-order case is conjectured. The source also writes the dimension as `n` and the signal-to-noise ratio as `\tau`; this note translates them to $d$ and $\beta$.
