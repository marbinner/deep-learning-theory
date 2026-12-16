---
type: result
summary: Under convexity, smoothness and a log-Sobolev inequality, the per-particle free-energy gap of the discretized finite-particle stochastic mean-field Langevin dynamics contracts each step, up to discretization, particle and variance errors.
rigor: proved
kind: theorem
provenance: published
source: "[[suzuki2023convergence]]"
locator: "Section 4.1, Theorem 2"
assumes: ["[[Convex measure-valued objective with smooth first variation]]", "[[Strongly convex smooth regularizer of the measure-valued objective]]", "[[Bounded Lipschitz first variation with bounded second variation]]", "[[Uniform log-Sobolev inequality along the dynamics]]", "[[Stochastic gradient of the first variation]]"]
independent-of: [data, target, architecture, initialization]
shows: []
quantity: ["[[Free energy of a measure-valued objective]]"]
uses: ["[[Free energy of a measure-valued objective]]", "[[Mean-field Langevin dynamics (definition)]]"]
models: []
architectures: []
about: ["[[Mean-field Langevin dynamics]]"]
review: draft
---

Let $G$ be a measure-valued objective satisfying [[Convex measure-valued objective with smooth first variation]], [[Strongly convex smooth regularizer of the measure-valued objective]] with regularizer curvatures $\lambda_1,\lambda_2>0$ and [[Bounded Lipschitz first variation with bounded second variation]] with the uniform bound $R_{\mathrm{bv}}$ and the Lipschitz constant $\Lambda$, and let the [[Uniform log-Sobolev inequality along the dynamics|log-Sobolev inequality]] hold with constant $\kappa_\tau>0$ at temperature $\tau>0$. Let $\hat\rho_k^{(N)}$ be the joint law of $N$ particles after $k$ steps of the space-discretized, finite-particle mean-field Langevin dynamics with stochastic gradient of [[Stochastic gradient of the first variation]], step sizes $\eta_k$ and gradient-variance $\sigma_{\mathrm{v},k}$, and let $F^{(N)}$ be the entropy-regularized objective of the joint law of the $N$ particles. If $\eta_k\le\lambda_1/(4\lambda_2)$ at every step, then

$$\frac{1}{N}\mathbb{E}\bigl[F^{(N)}(\hat\rho_{k+1}^{(N)})\bigr]-F_\tau(\rho^\star)\ \leq\ \exp\left(-\frac{\tau\kappa_\tau\eta_k}{2}\right)\left(\frac{1}{N}\mathbb{E}\bigl[F^{(N)}(\hat\rho_{k}^{(N)})\bigr]-F_\tau(\rho^\star)\right)+\eta_k\left(\delta_{\eta_k}+\frac{C_\lambda}{N}\right)+\Upsilon_k,$$

where the expectation is over the randomness of the stochastic gradients, $\rho^\star$ is the unique minimizer of the free energy, the discretization error is

$$\delta_{\eta}=C_1\bar\Lambda^2(\eta^2+\tau\eta),\qquad C_1=8\bigl[R_{\mathrm{bv}}^2+\lambda_2(c_r+\bar R^2)+D\bigr],\qquad \bar\Lambda=\Lambda+\lambda_2,$$

$\bar R$ is a bound on the second moment of one particle built from the initialization and the constants above, $C_\lambda=2\tau\Lambda\kappa_\tau(1+2c_\Lambda\bar R^2)+2\tau^2\Lambda^2\bar R^2$, and the gradient-variance term is

$$\Upsilon_k=4\eta_k\delta_{\eta_k}+(R_{\mathrm{bv}}+\lambda_2\bar R)\left(1+\sqrt{\tau/\eta_k}\right)\left(\eta_k^2\tilde\sigma_{\mathrm{v},k}\sigma_{\mathrm{v},k}+Q\eta_k^3\sigma_{\mathrm{v},k}^2\right)+\eta_k^2\bar\Lambda^2\sigma_{\mathrm{v},k}^2$$

under the smoothness of [[Smooth stochastic gradient of the first variation]], with its constants $Q$ and $\tilde\sigma_{\mathrm{v},k}$, and $\Upsilon_k=\sigma_{\mathrm{v},k}^2\eta_k$ without it.

The recursion holds at every step $k$, which is what makes the bound uniform in time: iterating it from any $k$ bounds the per-particle free-energy gap at all later steps by the same three error floors, the discretization error $\delta_\eta$, the particle-approximation error $C_\lambda/N$, and the gradient-variance term $\Upsilon_k$.

> [!notation]
> - $G$ — the measure-valued objective.
> - $D$ — the dimension of the parameter space of one particle.
> - $F$ — the free energy; its subscript denotes the temperature, and $F^{(N)}$ the entropy-regularized objective of the joint law of the $N$ particles, which the source writes `\mathscr{F}^{N}`.
> - $\tau$ — the temperature; the source writes it `\lambda`.
> - $\kappa_\tau$ — the log-Sobolev constant of the proximal Gibbs measures; the source writes it `\alpha`.
> - $\rho^\star$ — the minimizer of the free energy.
> - $\hat\rho^{(N)}$ — the joint law of the $N$ particles at an iteration; the source writes it `\mu_{k}^{(N)}`.
> - $N$ — the number of particles of the finite system; the wiki's `m` is the width of a layer, so this note writes the source's `N`.
> - $\lambda_1$, $\lambda_2$ — the lower and the upper curvature bounds of the regularizer, as in [[Strongly convex smooth regularizer of the measure-valued objective]].
> - $c_r$ — the constant of the quadratic upper bound on the regularizer, as in that note; $c_\Lambda$, the constant of the quadratic bound on the second variation of the loss term, is written by the source as `c_L`.
> - $\Lambda$ — the joint Lipschitz constant of the gradient of the first variation of the loss term, as in [[Bounded Lipschitz first variation with bounded second variation]]; the source writes it `L`.
> - $R_{\mathrm{bv}}$ — the uniform bound on the gradient of the first variation of the loss term, as in that note.
> - $W_2$ — the $2$-Wasserstein distance between distributions.
> - $\bar\Lambda$ — the sum $\Lambda+\lambda_2$ of the two Lipschitz constants of the dynamics; the source writes it `\bar{L}`.
> - $\bar R$ — the uniform bound on the second moment of one particle, built from the second moment of the initialization, $R_{\mathrm{bv}}$, $\lambda_1$, $\lambda_2$, $c_r$ and the temperature; the source writes it `\bar{R}`.
> - $C_1$ — the constant of the discretization error; the source writes it with the same subscript.
> - $C_\lambda$ — the constant of the $O(1/N)$ particle-approximation error; the source writes it with the same subscript.
> - $\delta_\eta$ — the one-step discretization error at step size $\eta$; the wiki's `\delta` is the same quantity for the noiseless recursion, and `\Delta_\eta` its abstract bound.
> - $\sigma_{\mathrm{v}}$ — the standard deviation of the stochastic gradient at step $k$, as in [[Stochastic gradient of the first variation]].
> - $\tilde\sigma_{\mathrm{v}}$ — the mean-square bound on the difference of the Jacobians of the stochastic gradient and of the full first variation, as in [[Smooth stochastic gradient of the first variation]].
> - $Q$ — the constant of the second-order remainder of the stochastic gradient, as in that note.
> - $\Upsilon$ — the gradient-variance term of the recursion; its subscript names the step, and the source writes it with the same letter.

```quote
#### Theorem 2 .

Under Assumptions 1, 2 and 3,
if $\eta_{k}\leq\lambda_{1}/(4\lambda_{2})$, we have

$\displaystyle\frac{1}{N}\mathbb{E}\left[\mathscr{F}^{N}(\mu_{k+1}^{(N)})\right]\!-\!\mathscr{F}(\mu^{*})\!\leq\!\exp(-\lambda\alpha\eta_{k}/2)\left(\frac{1}{N}\mathbb{E}\left[\mathscr{F}^{N}(\mu_{k}^{(N)})\right]\!-\!\mathscr{F}(\mu^{*})\!\right)\!+\!\eta_{k}\left(\delta_{\eta_{k}}\!+\!\frac{C_{\lambda}}{N}\right)\!+\!\Upsilon_{k},$

where
$\Upsilon_{k}=4\eta_{k}\delta_{\eta_{k}}+\left(R+\lambda_{2}\bar{R}\right)(1+\sqrt{\lambda/{\eta_{k}}})\left(\eta_{k}^{2}\tilde{\sigma}_{v,k}\sigma_{v,k}+Q\eta_{k}^{3}\sigma_{v,k}^{2}\right)+\eta_{k}^{2}(L+\lambda_{2})^{2}\sigma_{v,k}^{2}$ with Assumption 4,
and $\Upsilon_{k}=\sigma_{v,k}^{2}\eta_{k}$ without this additional assumption;
the expectation is taken with respect to the randomness $(\omega_{k^{\prime}})_{k^{\prime}=1}^{k}=((\omega_{k^{\prime}}^{i})_{i=1}^{N})_{k^{\prime}=1}^{k}$
of the stochastic gradient; and
$C_{\lambda}=2\lambda L\alpha(1+2c_{L}\bar{R}^{2})+2\lambda^{2}L^{2}\bar{R}^{2}$.
```

## Proof

The source builds the bound step by step in Appendix B: it compares one step of the discrete recursion with a continuous-time flow of duration at most the step size, as in the one-step interpolation argument of Vempala and Wibisono (2019) that [[nitanda2022convex]] applies to the infinite-particle dynamics; the log-Sobolev inequality gives the contraction of the free-energy gap, the smoothness assumptions bound the discretization error $\delta_\eta$ and the correlations between the next-step distribution and the stochastic gradient, and the propagation-of-chaos bound of Chen et al. (2022) gives the $C_\lambda/N$ particle-approximation error. The same machinery gives a uniform-in-time propagation of chaos (its Lemma 8), which is why the bound on the second variation of the loss term is needed.

## Remarks

- The source writes the temperature as `\lambda`, the log-Sobolev constant as `\alpha`, the joint law of the particles as `\mu_{k}^{(N)}`, its objective as `\mathscr{F}^{N}`, the minimizer as `\mu^{*}`, the Lipschitz constant as `L` and the second-moment bound as `\bar{R}`; here they are $\tau$, $\kappa_\tau$, $\hat\rho_k^{(N)}$, $F^{(N)}$, $\rho^\star$, $\Lambda$ and $\bar R$.
- This sharpens [[Noisy particle gradient descent converges linearly up to discretization error]] in three ways: it holds for the joint law of finitely many interacting particles rather than the distributional recursion, with an explicit $O(1/N)$ particle-approximation error; it allows a stochastic gradient, with the variance term $\Upsilon_k$ carried through the bound; and the contraction factor $\exp(-\tau\kappa_\tau\eta_k/2)$ may change with the step, so the bound applies to every step of the recursion rather than to a fixed step size from the start.
- The log-Sobolev inequality the theorem consumes is the one [[A strongly convex regularizer gives an explicit log-Sobolev constant for the proximal Gibbs measures]] verifies from a strongly convex regularizer and a bounded first variation; together the two theorems give a complete rate for the discretized algorithm without an assumed isoperimetric constant.
- The Wasserstein counterpart follows from the same bound: the source shows $W_2^2(\hat\rho_k^{(N)},(\rho^\star)^{\otimes N})\le\frac{2}{\tau\kappa_\tau}(F^{(N)}(\hat\rho_k^{(N)})-NF_\tau(\rho^\star))$ under convexity of the objective and the log-Sobolev inequality alone (its Assumptions 1 and 3), so a small per-particle gap makes the $N$ particles behave like an independent sample from $\rho^\star$, and for the mean-field neural network example it bounds the mean-square error of the network output up to an $O(1/N)$ term.