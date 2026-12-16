---
type: result
summary: "Under a quadratic approximation, quasi-equilibrium, low noise and Hessian-proportional Gaussian noise, the mean escape time from a valley grows exponentially with the barrier and the ratio of batch size to learning rate."
rigor: heuristic
provenance: published
source: "[[xie2021diffusion]]"
locator: "Section 3, Theorem 3.2, proved in Appendix A.2"
assumes: ["[[Quadratic loss near critical points]]", "[[Quasi-equilibrium near minima]]", "[[Small noise scale]]", "[[Escape is dominated by a most probable path through a saddle]]", "[[Small constant learning rate]]", "[[The discrete update is approximated by a stochastic differential equation]]", "[[Stochastic gradient descent (definition)]]", "[[Batch gradient is a centered Gaussian]]", "[[Gradient covariance equal to the Hessian]]"]
independent-of: [target, architecture, initialization, regime]
uses: ["[[Escape rate from a basin]]"]
quantity: ["[[Escape rate from a basin]]"]
about: ["[[Escape from minima under SGD]]"]
review: draft
---

Let $\theta^\star$ be a local minimum of the training objective $\mathcal{L}$ in a valley bounded by a saddle point $\theta^{\mathrm{s}}$ on the single most probable escape path. Suppose $\mathcal{L}$ is twice continuously differentiable, and that the Hessian at the saddle has only one negative eigenvalue, with the escape direction as its eigenvector. Let $h^\star$ and $h^{\mathrm{s}}$ be the eigenvalues of the Hessian at the minimum and at the saddle along the escape direction, with $h^\star>0$ and $h^{\mathrm{s}}<0$. Let $\Delta\mathcal{L}=\mathcal{L}(\theta^{\mathrm{s}})-\mathcal{L}(\theta^\star)$ be the loss barrier. Under the second-order Taylor approximation near critical points, quasi-equilibrium near the minimum, the low-temperature approximation, and Gaussian gradient noise whose covariance is the Hessian divided by the batch size, the mean escape time from the valley is

$$\tau=2\pi\frac{1}{|h^{\mathrm{s}}|}\exp\left[\frac{2B\,\Delta\mathcal{L}}{\eta}\left(\frac{s}{h^\star}+\frac{1-s}{|h^{\mathrm{s}}|}\right)\right],$$

where $s\in(0,1)$ is a path-dependent parameter. The escape rate is $\kappa=1/\tau$.

```quote
###### Theorem 3.2 (SGD Escapes Minima).

The loss function $L(\theta)$ is of class $C^{2}$ and n-dimensional. Only one most possible path exists between Valley a and the outside of Valley a. If Assumption 1, 2, and 3 hold, and the dynamics is governed by SGD, then the mean escape time from Valley a to the outside of Valley a is

$$\tau=2\pi\frac{1}{|H_{be}|}\exp\left[\frac{2B\Delta L}{\eta}\left(\frac{s}{H_{ae}}+\frac{(1-s)}{|H_{be}|}\right)\right],$$

where $s\in(0,1)$ is a path-dependent parameter, and $H_{ae}$ and $H_{be}$ are, respectively, the eigenvalues of the Hessians at the minimum $a$ and the saddle point $b$ corresponding to the escape direction $e$.
```

> [!notation]
> - $h^\star$ — the eigenvalue of the Hessian at the minimum along the escape path.
> - $h^{\mathrm{s}}$ — the negative eigenvalue of the Hessian at the saddle along the escape path.
> - $\Delta\mathcal{L}$ — the loss barrier between the minimum and the saddle.
> - $\tau$ — the mean time to escape the valley.
> - $s$ — the path-dependent parameter in $(0,1)$ that splits the barrier between the temperature at the minimum and that at the saddle.

## Derivation

The source uses a Kramers calculation for the Fokker–Planck equation of the diffusion approximation (Appendix A.2). In the valley the density is Gaussian with temperature $\eta h^\star/(2B)$ along the escape direction, so its covariance is $(\eta h^\star/(2B))/h^\star=\eta/(2B)$ and the inverse Hessian cancels; near the saddle the escape direction has negative eigenvalue $h^{\mathrm{s}}$ and temperature $-\eta h^{\mathrm{s}}/(2B)$, likewise set by the Hessian. Matching the probability current through the saddle to the probability in the valley gives the formula. The barrier is split at a point on the path: the part from the minimum to the split is crossed at the temperature near the minimum, and the rest at the temperature near the saddle.

## Remarks

- For pure SGLD, with isotropic injected noise, the source's Theorem 3.1 gives a mean escape time exponential in the barrier divided by the noise strength but independent of the batch size and learning rate in the exponent; the SGD formula has the extra factor $B/\eta$ multiplying the reciprocal curvatures.
- The source states that the dynamical time $t$ in its continuous-time dynamics is the product of the learning rate and the number of iterations (Section 2), and that both the iteration count and the dynamical time are exponential in the barrier and in $B/\eta$ (Section 5, Discussion).
- The Hessian-proportional covariance is the source's approximation near critical points (Section 2, Eq. (7)); the wiki records its Gaussian and covariance-equality parts as [[Batch gradient is a centered Gaussian]] and [[Gradient covariance equal to the Hessian]].
- The source reports experiments on the Styblinski–Tang function and on small fully connected networks across four datasets in which minus the logarithm of the measured escape rate is approximately linear in the reciprocal of the source's sharpness scaling (the factor by which rescaling multiplies the Hessian), in $B$, and in $1/\eta$ (Section 4, Figures 4 and 5, and Appendix D, Figures 10–12).
