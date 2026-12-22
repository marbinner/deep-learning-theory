---
type: result
summary: A one-hidden-layer network trained to equilibrium by Langevin dynamics on a teacher mixing a linear and a cubic component shows a first-order phase transition; in the modular-algebra model the test-error coefficient falls there.
rigor: heuristic
provenance: published
source: "[[rubin2024grokking]]"
locator: "Sections 3.1 and 3.2"
assumes: ["[[Langevin dynamics to equilibrium]]"]
independent-of: [initialization]
about: ["[[Grokking]]", "[[Abrupt transitions in training]]"]
review: draft
---

Let the target be $y = w^{\star} \cdot x + \varepsilon_3\, H_{3}(w^{\star} \cdot x)$, where $H_1$ and $H_3$ are the first two odd Hermite polynomials and $w^{\star}$ is a unit vector, and let a fully connected one-hidden-layer network with the error-function activation and mean-field scaling be trained to equilibrium by Langevin dynamics with noise of variance $\sigma^2$, the noise of the dynamics rather than a noise on the labels. In the joint limit of the data size, the width and the noise, the posterior over the input-layer weights becomes exactly a mixture of Gaussians centred on the saddles of its action, and the following holds.

> [!notation]
> - $\varepsilon_3$ — the strength of the cubic component of the target.
> - $u$ — the effective interaction, a combination of the hyperparameters that is invariant under the scaling.
> - $c$ — the label that marks a critical value: $u_c$ is the critical value of the effective interaction.
> - $\Phi$ — the overlap of a neuron's weights with the teacher's.
> - $\hat{\mathcal{S}}$ — the rescaled action of one neuron's weights in the scaling limit.
> - $a$ — the coefficient of the single discrepancy mode aligned with the target in the modular-algebra model; it measures the test-RMSE. The closest counterpart in the teacher-student model is the projection of the output on the cubic Hermite component, which the paper tracks (Figure 2c, Appendix D) but does not identify with a test-RMSE.

- For an effective interaction $u$ below its critical value $u_{c}$, the only saddle is at zero overlap with the teacher, the Gaussian feature-learning regime (Claim IV). The experiment of Figure 2c shows the cubic component of the output beginning its approach to the teacher's value only past the transition, which the claim does not state.
- At $u = u_{c}$ three saddles appear, two of them at a nonzero overlap with the teacher, and for a finite interval of $u$ they stay degenerate in the action: a mixed phase in which a finite fraction of the neurons aligns with the teacher.
- In the modular-algebra model the coefficient $a$, which measures the test-RMSE, remains constant up to a critical value of $u$ and begins to diminish past it, which the paper reads as grokking; in the teacher-student model the experiment shows the same shape in the cubic component of the output (Figure 2c).

```quote
Claim IV. First-order phase transition. For $u<u_{c}$ the only saddle is that at $\Phi=0$. Exactly at $u=u_{c}$ three saddles appear two of which are roughly at $\Phi=\pm|w_{*}|^{2}=\pm 1$. For some finite interval $u\in[u_{c},u_{c}+\Delta u]$, these saddles stay degenerate in $\mathcal{\hat{S}}$ value. [...] Notably $a$ measures the test-RMSE here, thus the fact that it remains constant and suddenly begins to diminish can also be understood as Grokking.
```

## Derivation

The paper extends the adaptive kernel approach, which decouples the read-out layer from the input layer in the mean-field scaling, with a variational Gaussian mixture approximation of the per-neuron action. In the scaling limit the action of each neuron's weights takes the form $d\,\hat{\mathcal{S}}(\Phi)$ with $d \gg 1$, where $\hat{\mathcal{S}}$ is the rescaled action and $\Phi$ the overlap of the neuron's weights with the teacher's, so the integrals over the weights can be done by saddle point, and more than one global saddle gives a mixture of Gaussians. The paper reads the transition as first order from the degenerate-saddle structure: at $u = u_{c}$ three saddles appear and stay degenerate in the action value over a finite interval (Claim IV); it does not check the structure against a definition of a first-order transition. For the second model, addition modulo a prime with a two-layer squared network, the symmetries of the task reduce the analysis to one discrepancy mode per Fourier mode, and the same structure of claims holds.

## Remarks

Both models are solved for one law of the data: inputs with independent Gaussian entries of variance one in the first, and the full table of a prime modulus in the second. The transition is one of the equilibrium, so it does not depend on the initialization. The analysis is in the equivalent-kernel limit, where the number of data points is taken to infinity and the summations over the data are replaced by integrals; the paper states that this limit washes out the generalization gap of grokking and keeps the feature-learning mechanism, and that away from it, for finite data sets and finite widths, the same phase transition appears together with delayed generalization (Appendix D). The transition is a transition in the equilibrium posterior of the trained network, not a statement about the training time of one run. The paper believes its formalism generalizes to deep networks and other architectures, and conjectures that first-order phase transitions are a potential underlying mechanism of grokking; it is not proved for any network outside the two models it solves.
