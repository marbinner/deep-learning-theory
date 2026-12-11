---
type: result
summary: "The maximum likelihood estimator of a spiked tensor of order k has loss of order 1 over the signal-to-noise ratio once that ratio exceeds a constant of order the square root of k log k."
rigor: proved
kind: theorem
provenance: published
source: "[[montanari2014statistical]]"
locator: "Theorem 2"
models: ["[[Tensor PCA]]"]
assumes: ["[[Spiked tensor model]]", "[[Tensor PCA maximum likelihood estimator]]", "[[Dimension tending to infinity]]"]
quantity: ["[[Spike recovery loss]]"]
uses: ["[[Spike recovery loss]]"]
independent-of: [target, architecture, initialization, objective]
review: draft
---

Let $T$ be an observation of a [[Spiked tensor model]] of order $k$, let $\hat v^{\mathrm{ML}}$ be the [[Tensor PCA maximum likelihood estimator]], and let $\mu_k = \sqrt{k\log k}\,(1+o_k(1))$ be such that the operator norm of the noise tensor $Z$ has limsup at most $\mu_k$ when $k$ is odd and limit $\mu_k$ when $k$ is even (Lemma 2.1). For $d$ large enough, if $\beta \ge \mu_k$ then for every $s > 0$

$$\operatorname{Loss}(\hat v^{\mathrm{ML}}, v^\star) \le \frac{2}{\beta}\,(\mu_k + s)$$

with probability at least $1 - 2\mathrm{e}^{-d s^2/(16k)}$, where $\operatorname{Loss}$ is the [[Spike recovery loss]]. The loss therefore tends to zero as the signal-to-noise ratio grows, and at a ratio of order $\sqrt{k\log k}$ it is bounded by a constant that depends on the order only, independently of the dimension.

```quote
Let $\mu_{k}$ be the sequence of real numbers introduced above. Letting $\mathbf{\widehat{v}}^{\mbox{\tiny\sc ML}}$ denote the maximum likelihood estimator (i.e. the solution of Tensor PCA), we have for $n$ large enough, and all $s>0$ [...] $\beta\geq\mu_{k}\Rightarrow{\sf Loss}(\mathbf{\widehat{v}}^{\mbox{\tiny\sc ML}},\mathbf{v_{0}})\leq\frac{2}{\beta}\left(\mu_{k}+s\right)\,,$ [...] with probability at least $1-2e^{-ns^{2}/(16k)}$.
```

> [!notation]
> - $\mu_k$ — the constant that bounds the operator norm of the noise tensor of order $k$ in the limit, with $\mu_k = \sqrt{k\log k}(1+o_k(1))$ as $k$ grows.
> - $s$ — the slack in the bound on the loss of the maximum likelihood estimator.

## Proof

The source proves it in Appendix B. By the optimality of the estimator, $\beta\langle v^\star, \hat v^{\mathrm{ML}}\rangle^k$ is at least $\beta$ minus the difference between the operator norm of the noise tensor and its projection on the planted tensor. That difference is a Lipschitz function of the Gaussian entries of the noise, so by Gaussian concentration it is at most $\mu_k + s$ with probability at least $1 - 2\mathrm{e}^{-ds^2/(16k)}$ (Lemma 2.1). Hence $\lvert \langle \hat v^{\mathrm{ML}}, v^\star \rangle \rvert \ge 1 - (\mu_k+s)/\beta$, and the loss $2 - 2\lvert \langle \hat v^{\mathrm{ML}}, v^\star \rangle \rvert$ is at most $2(\mu_k+s)/\beta$.

## Remarks

- The source writes the dimension `n`, the observed tensor `X`, the planted vector `v_0` and the estimator `\hat{v}^{ML}`; this note writes $d$, $T$, $v^\star$ and $\hat v^{\mathrm{ML}}$.
- The constants are not explicit: $\mu_k$ is given by an expression in Appendix B, evaluated there for $k = 3, 4, 5, 10, 100$, and its asymptotic form $\sqrt{k\log k}$ holds for large $k$ only.
- The theorem is about the exact maximizer of the tensor PCA problem, which the source notes is in general NP hard to compute; it is an information-theoretic statement about what computation without a limit achieves, and the polynomial-time algorithms of the model are analysed separately.
