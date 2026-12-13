---
type: result
summary: For every sub-Gaussian target and tolerance, Taylor polynomials on a grid in space and noise scale give a deep ReLU network that approximates the conditional noise mean with integrated squared error at most the squared tolerance.
rigor: proved
kind: theorem
provenance: published
source: "[[gao2026local]]"
locator: "Theorem 5.1"
assumes: ["[[Sub-Gaussian target distribution]]"]
independent-of: [target, initialization, objective, algorithm, regime]
about: ["[[Sampling guarantees for diffusion models]]"]
architectures: ["[[Diffusion models]]"]
review: draft
---

For every target $P$ with a [[Sub-Gaussian target distribution|sub-Gaussian tail]] of parameter $\kappa$, every pair of noise scales $0 < \mathrm{sigmin} \le \mathrm{sigmax}$ with $\mathrm{sigmin} \in (0, 1/2]$ and $\mathrm{sigmax} \ge 1$, and every tolerance $\delta \in (0, 1/2]$, there is a deep ReLU network $\upsilon_{0,P}$ with

$$\sup_{\sigma, x} \lVert \upsilon_{0,P}(\sigma, x) \rVert \le C\sqrt{\mathrm{logsize}}, \qquad \mathcal{E}_{\mathrm{sigmin}, \mathrm{sigmax}}(\upsilon_{0,P}; P) \le \delta^2,$$

where the integrated squared denoising error over $[\mathrm{sigmin}, \mathrm{sigmax}]$ with respect to $\mathrm{d}\sigma/\sigma$, and the logarithmic size parameter is $1 + \log(\mathrm{sigmax}/(\mathrm{sigmin}\,\delta))$. The network has size and width at most $C\,\mathrm{sigmin}^{-d}\,\mathrm{logsize}^{2d+5}$ and depth at most $C\,\mathrm{logsize}^2$, and its Lipschitz constant and the absolute values of its weights and biases are at most $(C\,\mathrm{sigmax}/(\mathrm{sigmin}\,\delta))^C$. The constants depend only on $d$ and $\kappa$.

```quote
Theorem 5.1 (Constructive ReLU approximation). [...] Fix $d,K$, $\underline{\sigma}\in(0,1/2]$, $\overline{\sigma}\geq 1$, and $\delta\in(0,1/2]$. Let $\Lambda=1+\log(\overline{\sigma}/(\underline{\sigma}\delta))$. For every $P\in\mathcal{P}(K)$ there is a deep ReLU network $f_{0,P}:\mathbb{R}^{d+1}\to\mathbb{R}^{d}$ with real weights and biases such that [...] $\mathcal{E}_{\underline{\sigma},\overline{\sigma}}(f_{0,P};P)\leq\delta^{2}.$ [...] The network has size and width at most $C\underline{\sigma}^{-d}\Lambda^{2d+5}$ and depth at most $C\Lambda^{2}$. [...]
```

> [!notation]
> - $P$ — the target distribution: the law of one observation of the data, a probability law on $\mathbb{R}^d$.
> - $\mathrm{sigmin}$, $\mathrm{sigmax}$ — the smallest and the largest noise scale of the training interval. The source writes them `\underline{\sigma}` and `\overline{\sigma}`; the wiki reads a decorated letter as the letter under it, and it reserves $\sigma$ for a standard deviation, so the endpoints get upright names.
> - $\upsilon_{0,P}$ — the approximating network for the target $P$: a deep ReLU network, not the empirical minimizer. The source writes it `f_{0,P}`; the wiki reserves $f$ for the output of the model.
> - $\mathrm{logsize}$ — the logarithmic size parameter $1 + \log(\mathrm{sigmax}/(\mathrm{sigmin}\,\delta))$ of the construction; it is not a Lipschitz constant. The source writes it `\Lambda`; the wiki reserves `\Lambda` for Lipschitz constants, so the parameter gets an upright name.
> - $\delta$ — the tolerance: the bound on the integrated squared denoising error.
> - $\mathcal{E}_{\mathrm{sigmin}, \mathrm{sigmax}}(\psi; P)$ — the integrated squared denoising error: the mean squared difference between $\psi$ and the conditional noise mean, integrated over the training scales with respect to $\mathrm{d}\sigma/\sigma$.
> - $\psi$ — a candidate noise predictor, the argument of the integrated squared denoising error. The wiki uses $\psi$ for variational parameters and updates elsewhere.
> - $C$ — a constant depending only on $d$ and $\kappa$; its value changes from line to line.

## Proof

In the source, Appendices A.1–A.4. The construction takes the analyticity level of [[The conditional noise mean is locally analytic in the observation and the noise scale]] proportional to the logarithmic size parameter and lays a deterministic grid of half-widths $\sigma/\mathrm{logsize}$ in scale and $\sigma/\sqrt{\mathrm{logsize}}$ in each coordinate. On each cell that meets the set where the posterior moment is at most the exponential of the logarithmic size parameter, the Taylor polynomial of the conditional noise mean at the grid node has geometrically decaying truncation error; the zero polynomial is taken on the remaining cells, and the local polynomials are blended by overlapping hat functions whose weights are nonnegative and sum to one. The network computes the weighted monomials and sums them. A spatial cutoff of order $(\kappa + \sigma)\sqrt{\mathrm{logsize}}$, allowed by the sub-Gaussian tail, controls the error outside the grid.

## Remarks

- The source writes the tail parameter `K` and the approximating network `f_{0,P}`; this note writes them $\kappa$ and $\upsilon_{0,P}$, because the wiki reserves $K$ for a kernel and $f$ for the output of the model.
- The factor $\mathrm{sigmin}^{-d}$ comes from the spatial resolution at the smallest scales: the spatial nodes at scale $\sigma$ number $(\kappa/\sigma)^d$ up to logarithmic factors, and their sum over the geometric scale grid is of order $\mathrm{sigmin}^{-d}$. On a fixed interval of scales the size grows only polylogarithmically in $\delta^{-1}$.
- The construction is deterministic and target-independent: the grid, the degrees and the blending weights do not depend on $P$; only the Taylor coefficients do, and they enter through the network's weights.
- The theorem is an existence statement about one network, not about what training finds. Its role is to bound the approximation error of the training class of [[Empirical denoising risk minimization]] and, through its covering entropy, its estimation error; the sub-Gaussian rate theorem of the paper turns the two into a sampling rate.
- The network approximates the conditional noise mean, not the score: the score of the noisy target is recovered from it by dividing by the noise scale and changing the sign ([[Denoising score matching]], Section 2.4 of the source).