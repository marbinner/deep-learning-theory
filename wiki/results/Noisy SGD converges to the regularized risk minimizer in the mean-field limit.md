---
type: result
summary: Regularized noisy SGD on a two-layer network converges to the unique minimizer of a free energy, within a risk that is within a constant times the parameter dimension over the inverse temperature of the optimum.
rigor: proved
kind: theorem
provenance: published
source: "[[mei2018mean]]"
locator: "Theorems 4 and 5"
assumes: ["[[One-pass SGD]]"]
uses: ["[[SGD converges to the distributional dynamics of a two-layer network]]", "[[The mean-field risk is convex in the distribution of neurons]]"]
review: draft
---

Consider the two-layer network of [[Mean-field limit (definition)]], trained by regularized noisy SGD

$$\theta_j^{k+1}=(1-2\lambda\varepsilon\xi(k\varepsilon))\theta_j^k+2\varepsilon\xi(k\varepsilon)\,(y_k-\hat y_k)\,\nabla_\theta\upsilon(x_k;\theta_j^k)+\sqrt{2\varepsilon\xi(k\varepsilon)/\beta}\,\omega_j^k ,$$

where $\omega_j^k$ are independent standard normal vectors in $\mathbb{R}^D$, $\lambda>0$ is the weight decay, bounded above and below by positive constants, and $\beta<\infty$ is the inverse temperature. Assume in addition that the potentials $V$ and $U$ are four times continuously differentiable with uniformly bounded derivatives (Assumption A4 of the source). The step size is the same as in [[SGD converges to the distributional dynamics of a two-layer network]]. Let $\rho_t$ solve the diffusion equation

$$\partial_t\rho_t=2\xi(t)\,\nabla_\theta\cdot\bigl(\rho_t\,\nabla_\theta\Psi_{\mathrm{reg}}(\theta;\rho_t)\bigr)+2\xi(t)\beta^{-1}\nabla_\theta\cdot(\rho_t\nabla_\theta\log\rho_t) ,\qquad \Psi_{\mathrm{reg}}(\theta;\rho)=\Psi(\theta;\rho)+\frac{\lambda}{2}\lVert\theta\rVert^2 .$$

Assume that the initial distribution $\rho_0$ is absolutely continuous, satisfies $\mathcal{E}_{\beta,\lambda}(\rho_0)<\infty$ and is $K_0$-sub-Gaussian. Then the free energy

$$\mathcal{E}_{\beta,\lambda}(\rho)=\frac{1}{2}R(\rho)+\frac{\lambda}{2}\int\lVert\theta\rVert^2\,\rho(\mathrm{d}\theta)-\beta^{-1}\operatorname{Ent}(\rho)$$

has a unique minimizer $\rho^\star_{\beta,\lambda}$, which satisfies

$$R(\rho^\star_{\beta,\lambda})\leq\inf_{\theta\in\mathbb{R}^{mD}}R_m(\theta)+C\,\frac{D}{\beta} ,$$

and $\rho_t$ converges weakly to $\rho^\star_{\beta,\lambda}$ as $t\to\infty$.

Moreover, for every tolerance $\zeta>0$ there are a constant $\kappa=\kappa(\zeta,\{K_i\})$, a time $T<\infty$ and a constant $C_1=C_1(\zeta,\{K_i\},\alpha)$ such that, with $\beta\geq \kappa D$, $m,1/\varepsilon\geq C_1\,\mathrm{e}^{C_1 T}D$ and $\varepsilon\geq 1/m^{10}$, for every $k\in[T/\varepsilon,10T/\varepsilon]$,

$$R_m(\theta^k)\leq\inf_{\rho}R_\lambda(\rho)+\zeta$$

with probability at least $1-\alpha$, where $R_\lambda(\rho)=R(\rho)+\lambda\int\lVert\theta\rVert^2\rho(\mathrm{d}\theta)$.

> [!notation]
> - $\beta$ — the inverse temperature of the noisy SGD noise.
> - $K_0$ — a positive constant such that $1/K_0\leq\lambda\leq K_0$ and the initial distribution is $K_0$-sub-Gaussian.
> - $\Psi_{\mathrm{reg}}(\theta;\rho)$ — the potential $\Psi$ plus the weight-decay term $\frac{\lambda}{2}\lVert\theta\rVert^2$.
> - $\mathcal{E}_{\beta,\lambda}(\rho)$ — the free energy of the distribution $\rho$.
> - $\operatorname{Ent}(\rho)$ — the entropy of the distribution $\rho$.
> - $\rho^\star_{\beta,\lambda}$ — the minimizer of the free energy.
> - $\zeta$ — the accuracy tolerance of the statement.
> - $\alpha$ — the failure probability of the statement.
> - $C_1$ — a constant that depends on the tolerance, the bounds in the assumptions and the failure probability.
> - $\kappa$ — a constant that depends on the tolerance and the bounds in the assumptions.
> - $\omega_j^k$ — the standard normal noise added to neuron $j$ at step $k$.

## Proof

Theorem 4 is proved in the source by the free energy decrease formula, Eq. (24), which shows that the right-hand side vanishes at the limit and that the limit is the unique minimizer of $\mathcal{E}_{\beta,\lambda}$. Theorem 5 combines this with the concentration and propagation-of-chaos bound of Theorem 3.

## Remarks

The source writes the width as `N`, the accuracy tolerance as `η`, and the failure probability as `δ`. This note uses $m$ and $\zeta$, because $\eta$ is the learning rate in the wiki's notation.

The theorem needs $\lambda>0$. Without weight decay the fixed point equation of the diffusion may have no normalizable solution ([[mei2018mean]], Section 3.1). The convergence time $T$ may depend on the parameter dimension $D$ and on the data distribution, but not on the width $m$.