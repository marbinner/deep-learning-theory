---
type: result
summary: Among codebooks of bounded codeword norm decoded linearly through white Gaussian noise, the simplex ETF has the largest large-deviations error exponent, uniquely up to rotation.
rigor: proved
kind: theorem
provenance: published
source: "[[papyan2020prevalence]]"
locator: "Theorem 5"
uses: ["[[Simplex equiangular tight frame]]"]
review: draft
---

Let $s = u_\gamma + z$, where $z \sim \mathcal{N}(0,\sigma^2 I)$ and the class index $\gamma$ is uniform on $\{1,\dots,C\}$ independently of $z$. A linear decoder assigns to $s$ the class

$$\hat\gamma(s) = \arg\max_c\left(\langle w_c,s\rangle + b^{(L)}_c\right),$$

where the rows $w_c$ of $W^{(L)}$ and the bias $b^{(L)}$ are free. Define the large-deviations error exponent

$$\beta = -\lim_{\sigma\to0}\sigma^2\log\mathbb{P}\{\hat\gamma(s)\ne\gamma\}.$$

Then the maximum of $\beta$ over codewords with $\lVert u_c\rVert\le1$ and over all decoders is

$$\beta^\star = \frac{C}{4(C-1)}.$$

It is attained when the codewords are the columns of a [[Simplex equiangular tight frame|simplex equiangular tight frame]] and $W^{(L)} = M^{\star}$, $b^{(L)} = 0$. Every maximizing codebook is a simplex ETF in some rotation, and for such a codebook $W^{(L)} = M^{\star}U^\top$, $b^{(L)} = 0$ is optimal.

> [!notation]
> - $c$ — the index of a class.
> - $\beta$ — the large-deviations error exponent of the decoder.
> - $s$ — the observation whose class is decoded.
> - $\gamma$ — the class index of the observation.
> - $z$ — the additive Gaussian noise.
> - $u_c$ — the codeword, or class mean, of class $c$.

## Proof

The source proves it in the supplementary material, Appendices C–G: a lower bound through the minimax two-point test, the optimality of the maximin codeword distance, and then the matching upper bound for the simplex ETF. The optimal exponent is $\frac{C}{C-1}\cdot\frac14$. The argument first reduces the ambient space to the linear span of the codewords, then uses the large-deviations principle for Gaussian noise.

## Remarks

The model is an abstraction of feature engineering: the codewords are the class means and the decoder is the last-layer classifier, and the noise is the within-class variability, which is taken to zero. The theorem says that an ideal designer of class means, facing that abstraction, would choose a simplex ETF. It does not say that gradient training of a network solves this design problem. The source writes the codewords as `\mu_c` and their maximum norm as one.
