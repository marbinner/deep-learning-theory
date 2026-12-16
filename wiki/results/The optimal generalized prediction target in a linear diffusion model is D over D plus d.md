---
type: result
summary: In a single-layer linear diffusion model on whitened d-dimensional data in R^D, with linear schedule, uniform time sampling and unit loss scaling, the generalized prediction target is optimal at the dimension ratio.
rigor: proved
kind: theorem
provenance: published
source: "[[jin2026understanding]]"
locator: "Theorem 3.2"
about: ["[[Diffusion models]]", "[[Flow matching]]"]
assumes: ["[[Whitened data on a low dimensional subspace]]", "[[Linear interpolation between data and noise]]", "[[Squared loss]]"]
independent-of: [initialization, algorithm]
architectures: ["[[Diffusion models]]"]
review: draft
---

Consider a single-layer linear diffusion model $z\mapsto Wz$ trained on [[Whitened data on a low dimensional subspace|whitened low-dimensional data embedded in $\mathbb{R}^D$]], with the time-linear diffusion schedule $\alpha=t$, $\sigma=1-t$ and a prediction target parameterized by

$$u = h x - (1-h)\varepsilon, \qquad h\in[0,1],$$

where $x$ is clean data and $\varepsilon$ is noise. With $t$ drawn uniformly from $[0,1]$, a time-shared linear weight $W$ and unit loss scaling $\kappa=1$ in the source's effective measure $q_\alpha\kappa^2$, the population optimal loss is minimized at

$$h^\star = \frac{D}{D+d}.$$

The source writes this scalar parameter as $k$, and its values $k=0$, $k=0.5$ and $k=1$ correspond up to rescaling to noise ($\varepsilon$), velocity ($v$) and clean-data ($x$) prediction, respectively. Thus the optimal target moves toward clean-data prediction as the ambient dimension $D$ grows relative to the intrinsic dimension $d$.

> [!notation]
> - $u$ — the generalized prediction target.
> - $h$ — the scalar parameter of the generalized prediction target in this note; the source writes it $k$.
> - $\alpha$ — the time variable of the diffusion schedule.
> - $\kappa$ — the scaling factor relating prediction errors between target spaces.
> - $q_\alpha$ — the sampling distribution of the time variable $\alpha$.

```quote
For the objective defined in Eq. (4), assuming $t\sim\mathcal{U}[0,1]$ and a loss weighting $\kappa=1$ (i.e., $\bm{w}=\bm{u}$), the optimal loss in Eq. (12) is minimized when:

$$k^{*}=\frac{D}{D+d}$$

(14)
```

## Proof

The source derives the equilibrium of the linear model's learning dynamics in Appendix C (Theorem 3.1), decomposing the optimal loss into a parallel intra-manifold and a perpendicular ambient contribution. Substituting the linear schedule and the generalized target coefficients and minimizing the resulting quadratic over $h$ gives the ratio $D/(D+d)$ (Appendix D).

## Remarks

- The closed form assumes a time-shared linear denoiser, whitened subspace data, Gaussian noise, uniform time sampling and $\kappa=1$; the source states that time conditioning, loss weighting and time sampling alter the optimum.
- The result is a statement about the population optimum of a single linear layer, not about a deep network after a finite number of gradient steps on a finite sample.
- The source also relates errors in different target spaces by a scaling factor $\kappa$ and uses its sign and magnitude to convert between target losses (Eq. (3) and Appendix A).
