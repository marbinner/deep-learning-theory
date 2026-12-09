---
type: result
summary: A fully connected one-hidden-layer network trained to equilibrium by Langevin dynamics on a teacher mixing a linear and a cubic component shows a first-order phase transition, at which the test error begins to fall.
rigor: heuristic
provenance: published
source: "[[rubin2024grokking]]"
locator: "Sections 3.1 and 3.2"
assumes: ["[[Gaussian label noise]]"]
independent-of: [data, initialization]
about: ["[[Grokking]]", "[[Abrupt transitions in training]]"]
review: draft
---

Let the target be $y = f^\star(x) + \varepsilon$, where $f^\star(x) = w^{\star} \cdot x + \varepsilon_3\, H_{3}(w^{\star} \cdot x)$, $H_1$ and $H_3$ are the first two odd Hermite polynomials and $w^{\star}$ is a unit vector, and let a fully connected one-hidden-layer network with the error-function activation and mean-field scaling be trained to equilibrium by Langevin dynamics with Gaussian noise of variance $\sigma^2$. In the joint limit of the data size, the width and the noise, the posterior over the input-layer weights becomes exactly a mixture of Gaussians centred on the saddles of its action, and the following holds.

> [!notation]
> - $\varepsilon$ — the label noise of the target.
> - $\varepsilon_3$ — the strength of the cubic component of the target.
> - $u$ — the effective interaction, a combination of the hyperparameters that is invariant under the scaling.
> - $c$ — the critical value of the effective interaction; $u_c$ is written for it.
> - $\Phi$ — the overlap of a neuron's weights with the teacher's.
> - $\hat{\mathcal{S}}$ — the rescaled action of one neuron's weights in the scaling limit.
> - $a$ — the coefficient of the cubic component of the network output, which measures the test error.

- For an effective interaction $u$ below its critical value $u_{c}$, the only saddle is at zero overlap with the teacher, the kernel regime; the network output has no component along the cubic Hermite mode, and the test error stays constant.
- At $u = u_{c}$ three saddles appear, two of them at a nonzero overlap with the teacher, and for a finite interval of $u$ they stay degenerate in the action: a mixed phase in which a finite fraction of the neurons aligns with the teacher.
- Past the transition the coefficient $a$ that measures the test error remains constant and then suddenly begins to diminish, which the paper reads as grokking.

```quote
Claim IV. First-order phase transition. For $u<u_{c}$ the only saddle is that at $\Phi=0$. Exactly at $u=u_{c}$ three saddles appear two of which are roughly at $\Phi=\pm|w_{*}|^{2}=\pm 1$. For some finite interval $u\in[u_{c},u_{c}+\Delta u]$, these saddles stay degenerate in $\mathcal{\hat{S}}$ value. [...] Notably $a$ measures the test-RMSE here, thus the fact that it remains constant and suddenly begins to diminish can also be understood as Grokking.
```

## Derivation

The paper extends the adaptive kernel approach, which decouples the read-out layer from the input layer in the mean-field scaling, with a variational Gaussian mixture approximation of the per-neuron action. In the scaling limit the action of each neuron's weights takes the form $d\,\hat{\mathcal{S}}(\Phi)$ with $d \gg 1$, where $\hat{\mathcal{S}}$ is the rescaled action and $\Phi$ the overlap of the neuron's weights with the teacher's, so the integrals over the weights can be done by saddle point, and more than one global saddle gives a mixture of Gaussians. The transition is first order because the saddles at zero and at nonzero overlap are distinct before the transition and only cross in action value at $u_{c}$. For the second model, addition modulo a prime with a two-layer squared network, the symmetries of the task reduce the analysis to one discrepancy mode per Fourier mode, and the same structure of claims holds.

## Remarks

The analysis is in the equivalent-kernel limit, where the number of data points is taken to infinity and the summations over the data are replaced by integrals; the paper states that this limit washes out the generalization gap of grokking and keeps the feature-learning mechanism, and that away from it, for finite data sets and finite widths, the same phase transition appears together with delayed generalization (Appendix D). The transition is a transition in the equilibrium posterior of the trained network, not a statement about the training time of one run. The paper conjectures that the same mechanism underlies grokking in general; it is not proved for any network outside the two models it solves.
