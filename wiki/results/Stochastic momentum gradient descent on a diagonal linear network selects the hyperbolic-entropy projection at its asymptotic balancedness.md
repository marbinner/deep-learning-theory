---
type: result
summary: On a diagonal linear network, stochastic momentum gradient descent converges to a hyperbolic-entropy Bregman projection whose scale is an asymptotic balancedness given by discrete trajectory sums.
rigor: proved
kind: theorem
provenance: published
source: "[[papazov2024leveraging]]"
locator: "Theorem 2"
assumes: ["[[Diagonal linear network (definition)]]", "[[Squared loss]]", "[[More parameters than samples]]", "[[Stochastic momentum gradient descent]]", "[[Convergence of momentum gradient iterates]]", "[[Nonzero asymptotic balancedness]]"]
independent-of: [data, target]
uses: ["[[Hyperbolic entropy]]", "[[Balancedness of a diagonal linear network]]", "[[Momentum gradient flow]]"]
shows: ["[[Implicit bias]]"]
about: ["[[Implicit bias of gradient descent]]", "[[Implicit bias of momentum]]"]
models: ["[[Diagonal linear network]]"]
architectures: []
review: draft
---

Consider the two-layer diagonal linear network in the factorization $c = a \odot q$, trained on the [[Squared loss]] on $n < d$ samples by [[Stochastic momentum gradient descent|stochastic momentum gradient descent]] with step size $\eta > 0$, momentum $\beta \in [0,1)$ and any batch size. Assume the iterates of the factors converge and that the asymptotic balancedness $\Delta_\infty = |a_\infty^2 - q_\infty^2|$ has no zero coordinate. Then the recovered predictor coefficient vector $c^{\mathrm{SMGD}} = a_\infty \odot q_\infty$ interpolates the data and satisfies

$$c^{\mathrm{SMGD}} = \arg\min_{c^\star \in \mathcal{S}} D_{\psi_{\Delta_\infty}}(c^\star, \tilde{c}_0),$$

where

$$\Delta_\infty = \Delta_0 \odot \exp\!\bigl(-(S_+ + S_-)\bigr), \qquad \tilde{c}_0 = \frac{1}{4}\left(w_{+,0}^2 \odot \mathrm{e}^{-2S_+} - w_{-,0}^2 \odot \mathrm{e}^{-2S_-}\right),$$

and $S_\pm$ are the finite trajectory sums of Lemma 2 of [[papazov2024leveraging]]:

$$S_\pm = \frac{1}{1-\beta}\sum_{k=1}^{\infty}\left[r\!\left(\frac{w_{\pm,k+1}}{w_{\pm,k}}\right) + \beta\, r\!\left(\frac{w_{\pm,k}}{w_{\pm,k+1}}\right)\right], \qquad r(z) = (z-1) - \log |z| .$$

```quote
#### Theorem 2 .

The solution ${\theta}^{\texttt{SMGD}}$ of SMGD (9) interpolates the dataset and satisfies the following implicit regularisation:

$\displaystyle{\theta}^{\texttt{SMGD}}=\argmin_{{\theta}^{\star}\in\mathcal{S}}\ D_{\psi_{{\Delta}_{\infty}}}({\theta}^{\star},\tilde{{\theta}}_{0}).$

In the above expression, $D_{\psi_{{\Delta}_{\infty}}}$ denotes the Bregman divergence with potential $\psi_{{\Delta}_{\infty}}$, where the asymptotic balancedness equals

$${\Delta}_{\infty}={\Delta}_{0}\odot\exp\big(-(S_{+}+S_{-})\big)$$

and
$\tilde{{\theta}}_{0}=\frac{1}{4}(w_{+,0}^{2}\odot\exp(-2S_{+}))-w_{-,0}^{2}\odot\exp(-2S_{-}))$
denotes a perturbed initialisation term.
```

> [!notation]
> - $c^{\mathrm{SMGD}}$ — the recovered predictor coefficient vector $a_\infty \odot q_\infty$; the source writes it $\theta^{\mathrm{SMGD}}$.
> - $\mathcal{S}$ — the set of interpolating coefficient vectors.
> - $\psi_{\Delta_\infty}$ — the hyperbolic entropy at scale $\Delta_\infty$.
> - $D_{\psi_{\Delta_\infty}}$ — its Bregman divergence.
> - $S_+$, $S_-$ — the finite discrete trajectory sums defined above.
> - $r$ — the nonnegative scalar function $r(z) = (z-1) - \log |z|$, with argument $z$.
> - $z$ — the positive scalar argument of $r$.
> - $\tilde{c}_0$ — the perturbed initialization.

## Proof

The source proves Theorem 2 in Appendix D by the discrete analogue of the time-varying mirror flow argument; it also proves in Corollary 3 that if the reparametrized iterates $w_{\pm,k}$ do not change sign during training, then the perturbed initialization is smaller than the square of the initial scale and $\Delta_\infty < \Delta_0$.

## Remarks

- As in the continuous case, the source states that $\Delta_\infty$ depends on the whole trajectory and cannot extract a closed formula in terms of the step size and momentum ([[papazov2024leveraging]], Section 4.1). The experiments indicate that the pair of step size and momentum acts through the single parameter $\tau = \eta/(1-\beta)^2$.
- The source could not prove that the iterates do not change sign for small $\tau$ in discrete time, although it believes it to be true; this is why the discrete sparsity comparison is conditional on the sign condition.
