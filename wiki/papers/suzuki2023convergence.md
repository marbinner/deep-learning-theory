---
type: paper
title: "Convergence of mean-field Langevin dynamics: Time and space discretization, stochastic gradient, and variance reduction"
authors: [Taiji Suzuki, Denny Wu, Atsushi Nitanda]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023)"
arxiv: "2306.07221"
summary: A unified convergence analysis of mean-field Langevin dynamics with finite particles, discrete time and stochastic gradients, covering full-gradient, SGD and SVRG versions and applications to two-layer networks and density estimation.
review: draft
---

## What it shows

- Studies the minimization of $F(\mu) = U(\mu) + \mathbb{E}_\mu[r]$ over probability measures $\mu$ on $\mathbb{R}^d$ with $U$ convex, and the mean-field Langevin dynamics (MFLD), the distribution-dependent SDE $\mathrm{d}X_t = -\nabla \frac{\delta F(\mu_t)}{\delta \mu}(X_t)\,\mathrm{d}t + \sqrt{2\lambda}\,\mathrm{d}W_t$ (Eq. (4)), which is a Wasserstein gradient flow of the entropy-regularized objective $F(\mu) + \lambda\,\mathrm{Ent}(\mu)$ (Eq. (5)).
- Gives three implementations: F-MFLD with the full gradient, SGD-MFLD with a minibatch gradient, and SVRG-MFLD with a variance-reduced gradient (Section 2.2, Eq. (6)).
- Proves a one-step contraction of the regularized objective for the discretized dynamics: under its Assumptions 1–3 and $\eta_k\leq\lambda_1/(4\lambda_2)$ — the log-Sobolev inequality of Assumption 3 for the minimizer $\mu^\star$ and the proximal Gibbs measures — the error contracts at rate $\exp(-\lambda\alpha\eta_k/2)$ per step, up to a step-size-dependent discretization term $\delta_{\eta_k}$, a finite-particle term $C_\lambda / N$ and a stochastic-gradient term $\Upsilon_k$; the bound is per-step, and the step size multiplies the discretization and finite-particle terms (Theorem 2).
- Specializes to constant step size: the error reaches $\varepsilon + O(1/N)$ with iteration complexity $O\bigl(\frac{\bar L^2}{\lambda\alpha^2}\frac{\log(\varepsilon^{-1})}{\varepsilon}\bigr)$ for SGD-MFLD, the simplification of the paper's exact expression that drops a second-order term (Eq. (8), (9)), and SVRG-MFLD improves the total gradient complexity over full-gradient MFLD by a factor of at least $\min\{n^{2/3}, \sqrt{n}(\alpha\varepsilon\lambda)^{-1/4}\}$ when the step size is at most $\lambda$ (Theorem 4 and the discussion after it).
- Verifies the log-Sobolev inequality under explicit bounds: when the first variation of the loss is bounded by $G$ and the regularizer is $\lambda_1$-strongly convex, as in its Assumption 1, the LSI holds with $\alpha \ge \frac{\lambda_1}{\lambda}\exp(-\frac{4G}{\lambda})$; under the assumptions alone, with the larger bound of the theorem's first assertion (Theorem 1).
- Applies the framework to two-layer neural networks in the mean-field regime, density estimation by MMD minimization and Stein variational inference by kernel Stein discrepancy minimization (Examples 1–3), and converts the objective bound into a Wasserstein bound on the law of the particles (Lemma 3).

> [!notation]
> - $\mu$ — a probability measure on the parameter space $\mathbb{R}^d$: the distribution of the neurons; the source writes it `\mu`.
> - $F$ — the objective to minimize: the loss $U$ plus the expected penalty $\mathbb{E}_\mu[r]$; the source writes it `F`.
> - $U$ — the convex loss of the measure $\mu$, as a functional of it; the source writes it `U`.
> - $r$ — the explicit penalty on a single parameter, as a function of it; the source writes it `r`.
> - $\mathrm{Ent}$ — the negative entropy of a measure, $-\int \log(\mathrm{d}\mu/\mathrm{d}w)\,\mathrm{d}\mu$, where $w$ ranges over the parameter space; the source writes it `\mathrm{Ent}`.
> - $\delta$ — a functional derivative, as in $\delta F/\delta\mu$; the source writes it this way.
> - $\alpha$ — the constant of the log-Sobolev inequality that the proximal Gibbs measures satisfy; the source writes it `\alpha`.
> - $N$ — the number of particles that approximate the measure $\mu$; the source writes it `N`.
> - $\Upsilon$ — the stochastic-gradient term $\Upsilon_k$ of the per-step bound of Theorem 2, of order the variance of the stochastic gradient times the step size without the paper's Assumption 4 and of higher order in the step size with it; the source writes it `\Upsilon_{k}`.
> - $C_\lambda$ — the constant of the finite-particle error term $C_\lambda / N$ in the objective bound; the source writes it `C_{\lambda}`.
> - $\bar L$ — the smoothness constant of the dynamics, the sum of the Lipschitz constant of the gradient and the strong-convexity constant of the regularizer; the source writes it `\bar{L}`.
> - $G$ — a bound on the first variation of the loss; the source writes it `R`.
> - $V$ — the potential of the standard Langevin dynamics in the reduction of Section 2: when $F$ is a linear functional, $F(\mu)=\int V(x)\,\mathrm{d}\mu(x)$; the source writes it `V`.
> - $\lambda_1$ — the strong-convexity constant of the regularizer $r$; the source writes it `\lambda_{1}`.
> - $\varepsilon$ — the accuracy the iteration complexity is measured at; the source writes it `\epsilon`.
> - $\mu^\star$ — the minimizer of the entropy-regularized objective.

## Limits

The analysis needs a convex loss in the distribution (Assumption 1) and a log-Sobolev inequality for every proximal Gibbs measure (Assumption 3); both are verified only for the three examples. The LSI constant is again exponential in $1/\lambda$ when the loss is only bounded rather than strongly regularized (Theorem 1). The rate contracts per step but the bound carries the finite-particle floor $C_\lambda/N$ and the discretization and gradient terms; the Wasserstein bound of Lemma 3 controls the law of the particles, not the law of the optimization. The statement of Theorem 2 is per-step with a step-size-dependent constant, not a uniform-in-time convergence to a neighbourhood.