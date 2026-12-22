---
type: result
summary: If the infinite system for the spectral moments of tied attention is cut at a finite degree, every moment is still followed, uniformly in time, up to an error that shrinks geometrically with that degree; this uses the large weight decay.
rigor: proved
kind: corollary
provenance: published
source: "[[xu2026highdimensional]]"
locator: "Corollary 2, proof in Appendix D.2"
assumes: ["[[Attention-indexed model]]", "[[Tied attention matrix]]", "[[Smooth loss of attention scores with weight decay above a threshold]]", "[[Attention factors with bounded operator norm and converging spectral moments]]", "[[One fresh sequence per step with learning rate at most of order one over d log d]]", "[[Token dimension tends to infinity at a fixed number of tokens and heads]]"]
uses: ["[[SGD on a tied attention matrix follows an infinite hierarchy of spectral moments]]"]
quantity: "[[Joint spectral moments of attention matrices]]"
models: ["[[Teacher-student setup]]"]
architectures: ["[[Transformers]]"]
about: ["[[Training dynamics of attention]]"]
review: draft
---

Take the setting of [[SGD on a tied attention matrix follows an infinite hierarchy of spectral moments]]. Cut the hierarchy at degree $N\geq2$: keep the equations of the moments of degree at most $N$, with their correct starting values, and set all moments of higher degree to zero. Then there are constants $s_0>\rho$ and $c$, which do not depend on $N$, on the word $\kappa$ or on the length $\tau_{\max}$ of the interval of time, such that for every large enough $N$ the cut system has a unique solution $\mu^{(N)}$ and

$$\sup_{\tau\in[0,\tau_{\max}]}\left\lvert\mu^{(N)}_\kappa(\tau)-\mu_\kappa(\tau)\right\rvert\leq c\left(\frac{\rho}{s_0}\right)^{N+1}s_0^{\lvert\kappa\rvert}$$

for every word $\kappa$.

```quote
Under the conditions of Theorem 2, there exist constants $s_{0}>C_{*}^{2}$ and $c<\infty$ independent of $M$, $\alpha$ and $T$ such that, for all sufficiently large $M$, the truncated ODE (13) has a unique solution and for every multi-index $\alpha$,
```

> [!notation]
> - $N$ — the degree at which the hierarchy is cut.
> - $\kappa$ — a word of indices of attention matrices, and $\lvert\kappa\rvert$ its length.
> - $\mu_\kappa$ — the joint spectral moment of the word $\kappa$ in the infinite system, and $\mu^{(N)}_\kappa$ its value in the system cut at degree $N$.
> - $\tau$ — rescaled training time.
> - $\tau_{\max}$ — the end of the interval of rescaled time.
> - $\rho$ — a bound on the operator norms of the attention matrices along the training path; the source writes it `C_*^2`.
> - $s_0$ — a constant larger than $\rho$ that sets the scale of the moments.
> - $c$ — a constant.

## Proof

Appendix D.2. In a norm that divides a moment of degree $\lvert\kappa\rvert$ by $s_0^{\lvert\kappa\rvert}$, the only error at the start is in the moments that were cut, and it is at most $(\rho/s_0)^{N+1}$. The equation for the error multiplies it by a factor that is below one when the weight decay is large, so the error at later times is at most a constant times the error at the start.

## Remarks

- **What is needed for a bound that is uniform in time.** The source says that the large weight decay is what makes the constants independent of the time interval, and that without it they would in general depend on the interval. Its solvable example shows the difference: with one token, the squared loss and no weight decay, the solutions of the cut system are polynomials in $\tau$ that match the Taylor expansion of the exact flow (Appendix D.3), and a polynomial does not stay close to a bounded path for long.
- The theorem says that the training of tied attention closes *approximately* on finitely many moments. It does not say how large $N$ must be for a given error in a given model, since the constants are not given.
- In the source's simulation with two tokens, a softmax and the squared loss, at $d=400$ and without weight decay, the agreement with SGD improves as the degree grows (Figure 1).
- For the slow phase of [[Untied attention matrix|untied matrices]] the source proves a bound of the same form, with constants that depend on the interval of time (Corollary 8 in Appendix F.2).
