---
type: result
summary: The squared distance of a resumed trajectory from its stopping point grows as a power law in the number of steps, and the exponent is driven by the learning rate, the batch size and the momentum.
rigor: empirical
provenance: published
source: "[[kunin2024limiting]]"
locator: "Section 8, Eq. (19) and Figure 7"
assumes: ["[[ImageNet]]", "[[Batch gradient is a centered Gaussian]]", "[[Quadratic loss near a possibly singular minimum]]", "[[SGD with constant momentum and weight decay]]", "[[Stochastic gradient descent (definition)]]"]
unreported: [initialization]
architectures: ["[[Convolutional networks]]"]
about: ["[[SGD noise]]"]
review: draft
---

Resume the training of a pre-trained network with [[Stochastic gradient descent (definition)|stochastic gradient descent]] at constant hyperparameters, and let the global displacement $\Delta_k = \theta_k - \theta_\star$ be measured from the point $\theta_\star$ where training stopped. The squared norm $\lVert\Delta_k\rVert^{2}$ grows as a power law in the number of steps $k$ with an exponent $c$,

$$\lVert\Delta_k\rVert^{2} \propto k^{c},$$

and the exponent is set by the optimization hyperparameters: $c = 1$ is standard Brownian diffusion, $c > 1$ super-diffusion and $c < 1$ sub-diffusion. On pre-trained convolutional networks resumed on ImageNet the learning rate and the momentum each drive $c$ into a different regime, in the way their damping ratio predicts; the batch size acts on $c$ non-monotonically. A larger learning rate underdamps the oscillations of the velocity and so, contrary to intuition, slows the global transport.

> [!notation]
> - $\Delta_k$ — the global displacement at step $k$: the difference between the parameters at step $k$ and at the point where training stopped.
> - $c$ — the exponent of anomalous diffusion: the exponent of the power law of the global displacement in the number of steps.
> - $\zeta_\ell$ — the damping ratio of the velocity oscillator in the $\ell$-th eigendirection of the Hessian: the factor that sets how fast the oscillations of the velocity in that direction damp.

```quote
While the squared norm of the local displacement is essentially constant, the squared norm of the global displacement $\|\Delta_{k}\|_{2}^{2}$ is monotonically growing for all networks, implying even once trained, the network continues to diverge from where it has been.
Indeed Fig. 1 indicates a power law relationship between global displacement and number of steps, given by $\|\Delta_{k}\|_{2}^{2}\propto k^{c}$. [...] As shown empirically in section 2, the squared norm $\|\Delta_{t}\|^{2}$ monotonically increases as a power law in the number of steps, suggesting its expectation is proportional to $t^{c}$ for some unknown, constant $c$. [...] Interestingly, a larger learning rate leads to underdamped oscillations, and the resultant temporal velocities’ anti-correlations reduce the exponent of anomalous diffusion. Thus contrary to intuition, a larger learning rate actually leads to slower global transport in parameter space. The batch size on the other hand, has no influence on the damping ratio, but leads to an interesting, non-monotonic influence on the diffusion exponent.
```

## Method

The source measures the global displacement along resumed training runs of pre-trained convolutional networks on ImageNet, on a log-log plot in the number of steps, and fits the exponent $c$ as the slope of a least-squares line (Figure 1). In the sweep of Figure 7 it resumes pre-trained ResNet-18 models from the default hyperparameters $\eta = 10^{-4}$, $B = 256$, $\beta = 0.9$, varying each one at a time and fitting $c$ from the trajectory of $\lVert\Delta_t\rVert^{2}$. The theory behind the exponent is Eq. (19) of the source: the expectation of the global displacement under the stationary distribution of the Ornstein–Uhlenbeck process in phase space, as a sum over the eigendirections of the Hessian of terms that depend on the damping ratio $\zeta_\ell$ of the harmonic oscillator in each, with $\zeta_\ell$ a function of the hyperparameters. The source writes the number of steps as `t` where it means discrete steps in the figure and the batch size `S`.

## Remarks

- The source does not prove that the exponent takes any value in a range, nor does it give a closed form for $c$ from Eq. (19): it says the explicit exponent is "not immediately clear" and reads the trends through the damping ratio. The statement is the measurement and the mechanism the source gives, not a formula.
- The source reports that the fitted exponent grows with the length of the trajectory fitted, at a diminishing rate (Appendix I.7, Figure 9), so the exponent is a property of the fitted window as much as of the hyperparameters.
- The three regimes of the damping ratio are the source's: critically damped oscillators give standard diffusion, overdamped ones super-diffusion up to $\lVert\Delta_t\rVert^{2} \propto t^{2}$, and underdamped ones oscillating correlations that can give sub-diffusion (Section 8).
- The observation predates the source: Baity-Jesi et al. (2018) noticed phases in the global displacement and Chen et al. (2020) that the exponent changes through training, as the source's related-work section records; neither reference is in the wiki's paper notes.
- The same runs show the local displacement stays near a constant ([[A resumed trajectory moves at a speed the batch size and momentum set]]): the trajectory keeps moving at a fixed speed and still wanders further and further from where it stopped, which is what an exponent different from one means. The connection between the two is the wiki's; the source states each separately.
