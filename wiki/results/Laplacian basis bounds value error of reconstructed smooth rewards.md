---
type: result
summary: "For a bounded-variation reward, the optimal value of its first-k Laplacian reconstruction differs from the true optimal value by at most the graph total variation over (1−γ) times the root of the first omitted eigenvalue."
rigor: proved
kind: theorem
provenance: published
source: "[[chandrasekar2026laplacian]]"
locator: "Section 3, Theorem 3.1, Equation (2); Appendix B.2"
assumes: ["[[Discounted Markov decision process]]", "[[Bounded graph variation]]"]
independent-of: [data, initialization, objective, algorithm, regime]
about: ["[[Generalization across reward functions]]"]
uses: ["[[Laplacian basis]]", "[[Graph total variation]]"]
review: draft
---

Let $M$ be a finite [[Discounted Markov decision process]], let $r_{\mathrm{s}}:\mathcal{S}\to\mathbb{R}$ be a state-dependent reward with [[Bounded graph variation]], and let $\hat r_{\mathrm{s},k}$ be its reconstruction from the first $k$ eigenvectors of the [[Laplacian basis]] induced by a fixed policy. Let $V^\star$ and $V^\star_k$ be the optimal value functions of $r_{\mathrm{s}}$ and $\hat r_{\mathrm{s},k}$. Then

$$\left\lVert V^\star-V^\star_k\right\rVert_\infty\leq\frac{\lVert r_{\mathrm{s}}\rVert_G}{(1-\gamma)\sqrt{\kappa_{k+1}}},$$

where $\lVert r_{\mathrm{s}}\rVert_G$ is the [[Graph total variation]] and $\kappa_{k+1}$ is the smallest graph Laplacian eigenvalue not included in the truncation.

```quote
#### Theorem 3.1 (Value Approximation Error Bound) .

Let $r:\mathscr{S}\to\mathbb{R}$ be a reward function with bounded variation11
1

A formal definition of bounded variation is provided in Eqn. 10 in Appendix B.1. Intuitively, it requires the reward function to vary smoothly over the state space. and $\mathbf{\hat{r}}_{k}$ its reconstruction using the first $k$ eigenvectors. Let $\mathbf{v}^{*}$ and $\mathbf{v}^{*}_{k}$ be their corresponding optimal value functions. Then,

$$\|\mathbf{v}^{*}-\mathbf{v}^{*}_{k}\|_{\infty}\leq\frac{\|r\|_{G}}{(1-\gamma)\sqrt{\lambda_{k+1}}},$$

(2)

where $\lambda_{k+1}$ is the smallest eigenvalue of the graph Laplacian not included in the truncation.
```

> [!notation]
> - $r_{\mathrm{s}}$ — the state-dependent reward.
> - $\hat r_{\mathrm{s},k}$ — the reward reconstructed from the first $k$ graph Laplacian eigenvectors.
> - $V^\star$ — the optimal value function for $r_{\mathrm{s}}$.
> - $G$ — the subscript of the graph total variation norm.
> - $\kappa_{k+1}$ — the smallest graph Laplacian eigenvalue not retained in the truncation.

## Proof

The source proves in Appendix B.2 that Parseval's theorem and the bounded-variation condition give the reward reconstruction error $\lVert r_{\mathrm{s}}-\hat r_{\mathrm{s},k}\rVert_\infty\leq\lVert r_{\mathrm{s}}\rVert_G/\sqrt{\kappa_{k+1}}$, and then applies the Bellman optimality contraction to propagate the reward error to the optimal value functions with factor $1/(1-\gamma)$.

## Remarks

- The source writes the reward as $r$, the graph total variation as $\lVert r\rVert_G$ and the first omitted Laplacian eigenvalue as $\lambda_{k+1}$; this note writes $r_{\mathrm{s}}$ and $\kappa_{k+1}$, because $\lambda$ is the penalty strength on the wiki.
- The proof also yields the looser-looking but direct bound $\lVert V^\star-V^\star_k\rVert_\infty\leq\lVert r_{\mathrm{s}}-\hat r_{\mathrm{s},k}\rVert_\infty/(1-\gamma)$ before substituting the Laplacian bound.
- The source notes that no fixed truncated Laplacian basis suffices for all rewards: rewards with substantial high-frequency content need larger $k$.
