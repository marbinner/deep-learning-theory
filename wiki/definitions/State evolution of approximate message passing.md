---
type: definition
kind: procedure
aliases: [State evolution, SE]
summary: A scalar recursion on the mean squared error, one step of which is the expected squared error of the nonlinearity applied to a noisy copy of the signal, that tracks the asymptotic performance of approximate message passing.
source: "[[donoho2009message]]"
locator: "Definition I.1, equations (10), (11)"
frameworks: ["[[Approximate message passing]]"]
review: draft
---

**State evolution** is the one-dimensional dynamical system on the formal mean squared error $s_t$ of [[Approximate message passing (algorithm)]] given by the recursion

$$s_{t+1} = \Psi(s_t), \qquad \Psi(s) := \mathbb{E}\left\{\left[g\left(U + \sqrt{s/\delta}\, G\right) - U\right]^2\right\},$$

where $U$ is a draw from the distribution of the entries of the signal, $G \sim \mathcal{N}(0, 1)$ is independent of $U$, $\delta = n/N$ is the undersampling fraction, and the expectation is over $U$ and $G$ alone. The nonlinearity $g$ acts on the noisy observation $U + \sqrt{s/\delta}\, G$; in the source the threshold of $g$ is a parameter $\lambda$ times the current error level, $\lambda\sqrt{s}$, and the threshold parameter is written $\lambda$ there. The map $\Psi$, the **MSE map**, is the same scalar function at every step; the implicit parameters — the signal model $\chi$, the two ratios $\delta$ and $\rho$, the threshold and the distribution of the entries of the signal — stay fixed during the evolution. The recursion is called "formal" because it tracks a quantity defined by the right-hand side, not a measured one; for AMP the source reports that the formal and the actual quantities match to within experimental accuracy (Finding 2 of [[donoho2009message]]).

```quote
Given implicit parameters $({\chi},\delta,\rho,\lambda,F)$, with $F=F_{X}$ the distribution of the random variable $X$. State Evolution is the recursive map (one-dimensional dynamical system): $\sigma^{2}_{t}\mapsto\Psi(\sigma^{2}_{t})$. [...] Here expectation is with respect to independent random variables $Z\sim{\sf N}(0,1)$ and $X$, whose distribution coincides with the empirical distribution of the entries of $x_{0}$.
```

> [!notation]
> - $s_t$ — the formal mean squared error of AMP after $t$ steps: the mean over entries of the signal of the expected squared error of the $t$-th estimate; the source writes it $\sigma_t^2$.
> - $\Psi$ — the MSE map: the scalar function of one variable that state evolution iterates.
> - $U$ — a draw from the distribution of the entries of the signal, as a random variable; the source writes it $X$.
> - $G$ — a standard Gaussian random variable, independent of $U$; the source writes it with the letter Z of its own notation.
> - $\chi$ — the signal model: $+$ for nonnegative, $\pm$ for signed, $\Box$ for entries bounded in $[-1, 1]$ ([[Canonical sparsity models of compressed sensing]]).
> - $\rho$ — the sparsity in the large-system limit: the number of nonzero coefficients of the signal per measurement.

## Remarks

- The recursion says: at every step the error of AMP behaves, in the large-system limit, like the error of a single scalar denoising problem, a signal $U$ observed in noise of variance $s/\delta$ and denoised by the same nonlinearity $g$ that the algorithm applies. The whole high-dimensional iteration is thereby replaced by one scalar map, which is why AMP is computable where belief propagation on $Nn$ messages is not.
- The source partitions the parameter space by the behaviour of $\Psi$: where $\Psi(s) < s$ on $(0, \mathbb{E}U^2]$ the recursion converges to zero and AMP recovers the signal; on the complement it does not (Definition I.1). The boundary is the sparsity threshold of [[The state-evolution phase boundary equals the compressed-sensing phase boundary of linear programming]].
- State evolution is a property of the algorithm, verified for AMP by simulation rather than proved at finite size; the source reports that the formal and the actual quantities match to within experimental accuracy (Finding 2 of [[donoho2009message]]); for plain iterative thresholding the same map fails to track the error, because after the first step the entries of the estimate become strongly dependent (Section I-F of [[donoho2009message]]).