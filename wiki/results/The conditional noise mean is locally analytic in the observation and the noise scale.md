---
type: result
summary: The conditional noise mean of the denoiser has a jointly holomorphic extension in the observation and the noise scale to a polydisc whose radii are set by the log posterior moment, with explicit Cauchy derivative bounds.
rigor: proved
kind: theorem
provenance: published
source: "[[gao2026local]]"
locator: "Theorem 3.1"
independent-of: [data, target, initialization, objective, algorithm, regime]
about: ["[[Sampling guarantees for diffusion models]]"]
architectures: ["[[Diffusion models]]"]
review: draft
---

For any target law $P$ on $\mathbb{R}^d$, the conditional noise mean $\mathfrak{m}(\sigma, x) = \mathbb{E}[z \mid x_\sigma = x]$ of [[Denoising score matching]] has a jointly holomorphic extension in the complex noise scale $\zeta$ and the complex observation $v$ to the polydisc

$$|\zeta - \sigma| < \frac{c\,\sigma}{\varrho}, \qquad \max_{1 \le i \le d} |v_i - x_i| < \frac{c\,\sigma}{\sqrt{\varrho}},$$

on which the extension has norm at most $C\sqrt{\varrho}$, provided $\sigma > 0$, $\varrho \ge 1$ and the posterior exponential moment satisfies $\Psi(\sigma, x) \le \mathrm{e}^\varrho$. Cauchy's estimates bound every mixed derivative:

$$\bigl\lVert \partial_\sigma^k \partial_x^\alpha \mathfrak{m}(\sigma, x) \bigr\rVert \le C\sqrt{\varrho}\, k!\,\alpha! \left(\frac{C\varrho}{\sigma}\right)^k \left(\frac{C\sqrt{\varrho}}{\sigma}\right)^{|\alpha|}.$$

The constants $c, C$ depend only on $d$. At any real center, taking $\varrho = \max\{1, \log \Psi(\sigma, x)\}$ gives local analyticity; for fixed $\sigma$ and $\varrho$, the same two radii hold at all centers outside a set of $q_\sigma$-probability at most $M_d \mathrm{e}^{-\varrho}$, uniformly over target laws.

```quote
Theorem 3.1 (Local joint analyticity). [...] There are constants $c,C>0$ depending only on $d$ with the following property. For an arbitrary probability law $P$, suppose that $\Psi(\sigma,x)\leq e^{L}$, where $\sigma>0$ and $L\geq 1$. Then $m^{*}$ has a jointly holomorphic extension in the complex scale $\zeta\in\mathbb{C}$ and observation $z\in\mathbb{C}^{d}$ to the polydisc [...] and the extension has complex Euclidean norm at most $C\sqrt{L}$. For $k\in\mathbb{N}_{0}$ and $\alpha\in\mathbb{N}_{0}^{d}$, its real derivatives satisfy [...]
```

> [!notation]
> - $P$ — the target distribution: the law of one observation of the data, a probability law on $\mathbb{R}^d$.
> - $\mathfrak{m}(\sigma, x)$ — the conditional noise mean: $\mathbb{E}[z \mid x_\sigma = x]$, the denoiser's target in the noise-prediction form of [[Denoising score matching]]. The source writes it `m^{*}`.
> - $v$ — a complex observation vector, the variable in which the extension is taken; $v_i$ is its $i$-th coordinate. The source writes it `z`; the wiki reserves $z$ for the standard Gaussian vector and $w$ for the weight vector of a unit.
> - $\zeta$ — the complex noise scale, the variable in which the extension is taken.
> - $\varrho$ — the level of the polydisc: the logarithm of the bound on the posterior exponential moment, which sets both radii. The source writes it `L`; the wiki reserves $L$ for the depth.
> - $\Psi(\sigma, x)$ — the posterior exponential moment $\mathbb{E}[\exp(c_0 \lVert u \rVert^2)]$ under the posterior of the target given $x_\sigma = x$, with $u = (x - y)/\sigma$ and $c_0 = 1/16$.
> - $u$ — the standardized displacement $(x - y)/\sigma$ of the target $y$ behind the observation $x$ at scale $\sigma$: the variable of the posterior exponential moment.
> - $q_\sigma$ — the density of $x_\sigma$: the law of the noisy observation at scale $\sigma$.
> - $M_d$ — the dimensional constant $(1 - 2c_0)^{-d/2}$, the expectation of the posterior exponential moment under $q_\sigma$.
> - $\alpha$ — a multi-index over the spatial coordinates, with $|\alpha|$ its order and $\alpha!$ the product of its factorials.
> - $c_0$ — the constant $1/16$ of the posterior exponential moment.
> - $c$ — a positive constant depending only on the dimension $d$: the constant of the two radii.
> - $C$ — a positive constant depending only on the dimension $d$: the constant of the norm bound and of the derivative bound; its value changes from line to line.
> - $a$ — the location of the atoms of the two-point target of Example 3.1 of the source, in the remark on the spatial radius.
> - $\beta$ — the order of the smoothing bias: the exponent of the noise scale in the bound.
> - $\mathrm{logsize}$ — the logarithmic size parameter $1 + \log(\mathrm{sigmax}/(\mathrm{sigmin}\,\delta))$ of the construction; it is not a Lipschitz constant. The source writes it `\Lambda`; the wiki reserves `\Lambda` for Lipschitz constants, so the parameter gets an upright name.
> - $\mathrm{sigmin}$, $\mathrm{sigmax}$ — the smallest and the largest noise scale of the training interval. The source writes them `\underline{\sigma}` and `\overline{\sigma}`; the wiki reads a decorated letter as the letter under it, and it reserves $\sigma$ for a standard deviation, so the endpoints get upright names.
> - $\delta$ — the tolerance: the bound on the integrated squared denoising error.

## Proof

In the source, Section 3.2. Bayes' formula rewrites the posterior at a nearby point by reweighting the posterior at the center with a Gaussian likelihood ratio; the ratio of the two exponentials extends holomorphically to complex $(\zeta, v)$, and the posterior moment bound keeps its denominator away from zero on the polydisc. Cauchy's formula on the polydisc then gives the derivative bound.

## Remarks

- The source writes the denoiser as `m^{*}`, the analyticity level as `L` and the complex observation as `z`; this note writes the denoiser $\mathfrak{m}$, the level $\varrho$ and the complex observation $v$, because the wiki reserves $m$ for the width, $L$ for the depth and $z$ for the standard Gaussian vector, and writes the real Gaussian vector $z$ as the source does.
- The two radii are of different orders in $\varrho$: the scale radius shrinks like $\sigma/\varrho$ and the spatial radius like $\sigma/\sqrt{\varrho}$. Example 3.1 of the source shows that the spatial radius cannot be of order $\sigma$ at every center, even for a bounded two-point target, where it is of order $\sigma^2/a$ with $a$ the location of the atoms of the two-point target.
- Corollary 3.1 of the source turns the bound around: under [[Gaussian smoothing bias of order beta]], at every noise scale $\sigma \in (0, 1]$ there is a set of $q_\sigma$-probability at least one minus half the smoothing bias at that scale on which the two radii are of order $\sigma$ with a norm bound depending only on $d$; here $\beta$ is the order of the smoothing bias that the condition declares, in $(0, 2]$, and it is not a smoothness on the support, which the cube condition measures by $s$.
- The exceptional set is where the posterior exponential moment is large, that is, where the posterior of the target given the observation is far from Gaussian. The bound is uniform over target laws because the expectation of $\Psi$ under $q_\sigma$ depends only on $d$ (Lemma 3.1 of the source).
- This theorem is the regularity input to the two approximation results of [[gao2026local]]: the radii set the grid spacings $\sigma/\mathrm{logsize}$ and $\sigma/\sqrt{\mathrm{logsize}}$ of the local Taylor construction, where $\mathrm{logsize}$ is the logarithmic size parameter that the approximation theorem of the paper declares for its construction, and the derivative bound sets the Taylor degrees.