---
type: result
summary: The full-gradient and mini-batch stochastic mean-field Langevin dynamics reach an excess free energy of order epsilon plus O(1/N) in a stated number of iterations, with smaller total gradient complexity for the stochastic one.
rigor: proved
kind: theorem
provenance: published
source: "[[suzuki2023convergence]]"
locator: "Section 4.2, Theorem 3"
assumes: ["[[Convex measure-valued objective with smooth first variation]]", "[[Strongly convex smooth regularizer of the measure-valued objective]]", "[[Bounded Lipschitz first variation with bounded second variation]]", "[[Uniform log-Sobolev inequality along the dynamics]]", "[[Stochastic gradient of the first variation]]", "[[Bounded per-observation first variation of the measure-valued objective]]"]
independent-of: [data, target, architecture, initialization]
shows: []
quantity: ["[[Free energy of a measure-valued objective]]"]
uses: ["[[Free energy of a measure-valued objective]]", "[[Mean-field Langevin dynamics (definition)]]"]
models: []
architectures: []
about: ["[[Mean-field Langevin dynamics]]"]
review: draft
---

Let the assumptions of [[A one-step recursion bounds the free-energy gap of the discretized mean-field Langevin dynamics]] hold, with the loss term of the objective an expectation of a per-observation loss satisfying [[Bounded per-observation first variation of the measure-valued objective]] with bound $R_{\mathrm{po}}$, and let the dynamics take the mini-batch stochastic gradient of batch size $B$ (the full gradient is the case $B=\infty$, where $\sigma_{\mathrm{v},k}=0$). With a fixed step size $\eta$ satisfying $\tau\kappa_\tau\eta\le 1/4$ and $\eta\le\lambda_1/(4\lambda_2)$, the per-particle free-energy gap after $k$ steps obeys

$$\frac{1}{N}\mathbb{E}\bigl[F^{(N)}(\hat\rho_{k}^{(N)})\bigr]-F_\tau(\rho^\star)\ \leq\ \exp\left(-\frac{\tau\kappa_\tau\eta k}{2}\right)\Delta_0+\frac{4}{\tau\kappa_\tau}\bar\Lambda^2C_1\bigl(\tau\eta+\eta^2\bigr)+\frac{4}{\tau\kappa_\tau\eta}\bar\Upsilon+\frac{4C_\lambda}{\tau\kappa_\tau N},$$

where $\Delta_0$ is the initial per-particle gap, $\bar\Upsilon$ is the accumulated gradient-variance term

$$\bar\Upsilon=4\eta\delta_\eta+\bigl[R_{\mathrm{po}}+\lambda_2\bar R+(\Lambda+\lambda_2)^2\bigr]\bigl(1+\sqrt{\tau/\eta}\bigr)\eta^2\frac{R_{\mathrm{po}}^2}{B}+(R_{\mathrm{po}}+\lambda_2\bar R)R_{\mathrm{po}}\bigl(1+\sqrt{\tau/\eta}\bigr)\eta^3\frac{R_{\mathrm{po}}^2}{B}$$

under the smoothness part (ii) of [[Bounded per-observation first variation of the measure-valued objective]], and $\bar\Upsilon=\frac{R_{\mathrm{po}}^2}{B}\eta$ without it. For a given target $\varepsilon>0$, step sizes and a batch size of the order the source states make the right-hand side $\varepsilon+\frac{4C_\lambda}{\tau\kappa_\tau N}$, and the iteration complexity is

$$k=O\left(\frac{\bar\Lambda^2}{\kappa_\tau\varepsilon}+\frac{\bar\Lambda}{\sqrt{\tau\kappa_\tau\varepsilon}}\right)\frac{1}{\tau\kappa_\tau}\log(\varepsilon^{-1}),$$

with a batch size that the smoothness part (ii) reduces by a factor of order $\eta+\sqrt{\eta\tau}$.

On a finite-sum loss of $n$ observations, the full-gradient method needs $O(n)$ gradient evaluations per iteration and total complexity $O(nk)$, while this method needs $O(B)$ per iteration; it therefore has smaller total complexity whenever $B<n$, and at the parameter choice the source gives, a $\sqrt n$-factor reduction of the total complexity.

> [!notation]
> - $D$ — the dimension of the parameter space of one particle.
> - $F$ — the free energy; its subscript denotes the temperature, and $F^{(N)}$ the entropy-regularized objective of the joint law of the $N$ particles, as in [[A one-step recursion bounds the free-energy gap of the discretized mean-field Langevin dynamics]].
> - $\tau$ — the temperature; the source writes it `\lambda`.
> - $\kappa_\tau$ — the log-Sobolev constant of the proximal Gibbs measures; the source writes it `\alpha`.
> - $\rho^\star$ — the minimizer of the free energy.
> - $\hat\rho^{(N)}$ — the joint law of the $N$ particles at an iteration; the source writes it `\mu_{k}^{(N)}`.
> - $N$ — the number of particles of the finite system; the wiki's `m` is the width of a layer, so this note writes the source's `N`.
> - $\lambda_1$, $\lambda_2$ — the curvature bounds of the regularizer, as in [[Strongly convex smooth regularizer of the measure-valued objective]].
> - $\bar R$ — the bound on the second moment of one particle, as in [[A one-step recursion bounds the free-energy gap of the discretized mean-field Langevin dynamics]].
> - $\Lambda$ — the joint Lipschitz constant of the gradient of the first variation of the loss term, as in [[Bounded Lipschitz first variation with bounded second variation]]; the source writes it `L`.
> - $\bar\Lambda$ — the sum $\Lambda+\lambda_2$; the source writes it `\bar{L}`.
> - $C_1$, $C_\lambda$ — the constants of the discretization and particle-approximation errors, as in that note.
> - $\delta_\eta$ — the one-step discretization error at step size $\eta$, as in that note.
> - $R_{\mathrm{po}}$ — the uniform bound on the gradient of the per-observation first variation, as in [[Bounded per-observation first variation of the measure-valued objective]].
> - $\bar\Upsilon$ — the accumulated gradient-variance term of the bound; the source writes it with an overline on `\Upsilon`.
> - $\Delta_0$ — the initial per-particle free-energy gap; the source writes it with the same letter.
> - $\varepsilon$ — the target accuracy of the free-energy gap.

```quote
#### Theorem 3 .

Suppose that $\eta_{k}=\eta~(\forall k\in\mathbb{N}_{0})$ and $\lambda\alpha\eta\leq 1/4$ and $\eta\leq\lambda_{1}/(4\lambda_{2})$.
Under Assumptions 1, 2, 3 and 5, it holds that

$\displaystyle\frac{1}{N}\mathbb{E}[\mathscr{F}^{N}(\mu_{k}^{(N)})]-\mathscr{F}(\mu^{*})\leq\exp\left(-\lambda\alpha\eta k/2\right)\Delta_{0}+\frac{4}{\lambda\alpha}\bar{L}^{2}C_{1}\left(\lambda\eta+\eta^{2}\right)+\frac{4}{\lambda\alpha\eta}\bar{\Upsilon}+\frac{4C_{\lambda}}{\lambda\alpha N},$

(8)

where $\bar{\Upsilon}=4\eta\delta_{\eta}+\left[R+\lambda_{2}\bar{R}+(L+\lambda_{2})^{2}\right](1+\sqrt{{\tfrac{\lambda}{\eta}}})\eta^{2}\frac{R^{2}}{B}+\left(R+\lambda_{2}\bar{R}\right)R(1+\sqrt{{\tfrac{\lambda}{\eta}}})\eta^{3}\frac{R^{2}}{B}$ under Assumption 5-(ii), and
$\bar{\Upsilon}=\frac{R^{2}}{B}\eta$ without this additional assumption.
```

## Proof

The source sums the one-step recursion of [[A one-step recursion bounds the free-energy gap of the discretized mean-field Langevin dynamics]] over the steps in Appendix C, with the variance of the mini-batch estimator bounded by $R_{\mathrm{po}}^2/B$ under part (i) of its Assumption 5, and reads off the iteration complexity by balancing the four error terms; it notes that the bound is a mean-field generalization of the rate of Vempala and Wibisono (2019) for discrete-time Langevin dynamics, and that its objective upper bounds the KL divergence to the product minimizer up to a factor $\tau$, which the same appendix shows.

## Remarks

- The source writes the temperature as `\lambda`, the log-Sobolev constant as `\alpha`, the Lipschitz constants as `L` and `\bar{L}`, and the target accuracy as `\epsilon`; here they are $\tau$, $\kappa_\tau$, $\Lambda$, $\bar\Lambda$ and $\varepsilon$. The batch-size bounds the source states are $B\ge 4[(1+R_{\mathrm{po}})(R_{\mathrm{po}}+\lambda_2\bar R)+(\Lambda+\lambda_2)^2]R_{\mathrm{po}}^2(\eta+\sqrt{\eta\tau})/(\tau\kappa_\tau\varepsilon)$ under part (ii) and $B\ge 4R_{\mathrm{po}}^2/(\tau\kappa_\tau\varepsilon)$ without it.
- The stochastic version is what makes the discretized dynamics practical and what gives the complexity gain on a finite sum: the full-gradient method pays $O(n)$ per iteration on a finite-sum loss, while the mini-batch version pays $O(B)$, and the source's choice of parameters reaches error $\varepsilon+O(1/N)$ with a $\sqrt n$-factor smaller total complexity. The mini-batch size can be reduced by the factor $\eta+\sqrt{\eta\tau}$ under the additional smoothness of part (ii) of [[Bounded per-observation first variation of the measure-valued objective]].
- The iteration complexity matches the form of the discrete Langevin rate up to the mean-field constants: with the second-order term dropped, it is $O\bigl(\frac{\bar\Lambda^2}{\tau\kappa_\tau^2}\frac{\log(\varepsilon^{-1})}{\varepsilon}\bigr)$, the same shape as the complexity of the unadjusted Langevin algorithm under a log-Sobolev inequality, with the mean-field substitutes $\bar\Lambda$ for the smoothness constant and $\kappa_\tau$ for the log-Sobolev constant.