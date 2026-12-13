---
type: result
summary: On the unit cube, one spatial grid of width r serves every noise scale down to r to the power s, and a deep ReLU network approximates the denoiser with integrated squared error of order r to the power 2s and size of order r to the minus d.
rigor: proved
kind: theorem
provenance: published
source: "[[gao2026local]]"
locator: "Theorem 5.2"
assumes: ["[[Holder density bounded away from zero on the unit cube]]"]
independent-of: [target, initialization, objective, algorithm, regime]
about: ["[[Sampling guarantees for diffusion models]]"]
architectures: ["[[Diffusion models]]"]
review: draft
---

For every density $g$ on the unit cube $\Xi = [0, 1]^d$ that is bounded between $\kappa$ and $M$ and Hölder smooth of order $s > 2$ up to the boundary (the target law $P$ of [[Holder density bounded away from zero on the unit cube]]), every $\mathrm{sigmax} \ge 1$ and every tolerance $\delta \in (0, 1/2]$, there is a deep ReLU network $\upsilon_0$ that, at the stopping scale $\mathrm{sigmin} = r^s$ with $\mathrm{logsize} = 1 + \log(\mathrm{sigmax}/(\mathrm{sigmin}\,\delta))$, satisfies

$$\mathcal{E}_{\mathrm{sigmin}, \mathrm{sigmax}}(\upsilon_0; P) \le C\,(r^{2s} + \delta^2)$$

for every grid width $r \in (0, r_0]$ with $1/r$ an integer. Its depth is at most $C\,\mathrm{logsize}^2$, its size and width are at most $C\,r^{-d}\,\mathrm{logsize}^{2d+5}$, each output coordinate is bounded by $C\sqrt{\mathrm{logsize}}$, and its weights, biases and Lipschitz constant are at most $(C\,\mathrm{sigmax}/(\mathrm{sigmin}\,\delta))^c$. The constants depend only on $d$, $s$, $\kappa$ and $M$.

```quote
Theorem 5.2 (ReLU approximation for Hölder densities on a cube). [...] Take $r\in(0,r_{0}]$ with $1/r$ an integer, $\overline{\sigma}\geq 1$ and $\delta\in(0,1/2]$. Set $\underline{\sigma}=r^{s}$ and $\Lambda=1+\log(\overline{\sigma}/(\underline{\sigma}\delta))$. For every $P\in\mathcal{P}_{s}(\mathcal{D},\kappa,M)$ there is a deep ReLU network $f_{0}$ satisfying [...] $\mathcal{E}_{\underline{\sigma},\overline{\sigma}}(f_{0};P)\leq C(r^{2s}+\delta^{2}).$ [...] Its depth is at most $C\Lambda^{2}$, and its size and width are at most $Cr^{-d}\Lambda^{2d+5}$. [...]
```

> [!notation]
> - $r$ — the width of the single spatial grid on the cube; the stopping noise scale is $r^s$. The wiki uses $r$ for ranks, radii and latent dimensions elsewhere.
> - $g$ — the density of the target distribution, with respect to Lebesgue measure. The source writes it `p`; the wiki reserves $p$ for the number of trainable parameters.
> - $s$ — the order of the Hölder smoothness of the density on the cube, greater than two. The integer order of the derivatives that the Hölder norm bounds is one below the ceiling of $s$.
> - $\kappa$ — the lower bound on the density on the cube.
> - $M$ — the upper bound on the Hölder norm of the density.
> - $\mathrm{logsize}$ — the logarithmic size parameter $1 + \log(\mathrm{sigmax}/(\mathrm{sigmin}\,\delta))$ of the construction; it is not a Lipschitz constant. The source writes it `\Lambda`; the wiki reserves `\Lambda` for Lipschitz constants, so the parameter gets an upright name.
> - $\upsilon_0$ — the approximating network for the cube density, at the stopping scale $\mathrm{sigmin} = r^s$. The source writes it `f_{0}`; the wiki reserves $f$ for the output of the model.
> - $\mathrm{sigmin}$, $\mathrm{sigmax}$ — the smallest and the largest noise scale of the training interval, as [[A deep ReLU network approximates the denoiser across noise scales with size inverse to the stopping scale to the d]] declares them.
> - $\mathcal{E}_{\mathrm{sigmin}, \mathrm{sigmax}}(\psi; P)$ — the integrated squared denoising error, as [[A deep ReLU network approximates the denoiser across noise scales with size inverse to the stopping scale to the d]] declares it.
> - $\psi$ — a candidate noise predictor, the argument of the integrated squared denoising error. The wiki uses $\psi$ for variational parameters and updates elsewhere.
> - $C$, $c$ — positive constants depending only on $d$, $s$, $\kappa$ and $M$; their values change from line to line.

## Proof

In the source, Appendices C.1–C.3. On one spatial grid of width $r$, the density is replaced by a piecewise polynomial density that matches it to uniform accuracy of order $r^s$. The stability of Proposition 3.1 bounds the integrated squared error of replacing the denoiser of the true density by that of the approximation by the Kullback–Leibler divergence between the two densities, which is of order $r^{2s}$; the divergence is controlled because the density is bounded away from zero on the cube. The network approximates the Gaussian convolution of each cell polynomial, and the same integral weighted by the standardized noise, with the exact cell limits; the lower bound on the density controls the division on a set of high probability. On the interval $[r, 2r]$ an interpolation joins this predictor to the one that [[A deep ReLU network approximates the denoiser across noise scales with size inverse to the stopping scale to the d]] gives from local analyticity.

## Remarks

- The source writes the cube `\mathcal{D}`, the density `p` of the target and the piecewise polynomial `g`, the approximating network `f_{0}` and the two denoisers `m_{p}`, `m_{g}`; this note writes the cube $\Xi$, the target density $g$ (as [[Holder density bounded away from zero on the unit cube]] does), the network $\upsilon_0$, and names the piecewise polynomial and the denoisers in words, because the wiki reserves $\mathcal{D}$, $p$ and $f$,.
- The size $r^{-d}$ is the advantage of the cube: the general construction of [[A deep ReLU network approximates the denoiser across noise scales with size inverse to the stopping scale to the d]] needs size of order $r^{-sd}$ at the same stopping scale $r^s$, because its grid refines with the noise scale, while here one grid serves every scale from $r^s$ to $2r$ (Section 4.2 of the source).
- The stability bound behind the construction, Proposition 3.1 of the source, says that for two densities on the cube bounded between $\kappa$ and $M$, the integrated squared difference of their denoisers over any interval of scales is at most the Kullback–Leibler divergence between the densities, which is at most the square of their uniform distance divided by $\kappa$; it holds over all noisy observations, including those outside the cube, and independently of the length of the scale interval.
- As in [[A deep ReLU network approximates the denoiser across noise scales with size inverse to the stopping scale to the d]], this is an existence statement about one network, not about what training finds; [[The diffusion sampler recovers a cube density at the minimax total variation rate]] turns it into a sampling rate through the estimation error of the empirical minimizer.