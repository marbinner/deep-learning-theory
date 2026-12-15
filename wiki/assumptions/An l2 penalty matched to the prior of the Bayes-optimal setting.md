---
type: assumption
summary: The training objective adds an l2 penalty on the parameters whose coefficient is the one that makes the penalty the negative logarithm of the prior of the Bayes-optimal setting.
axis: objective
source: "[[martin2026gradient]]"
locator: "Appendix F.5"
review: draft
---

The training objective is the empirical loss plus an $\ell_2$ penalty on the parameters, the penalty being the trace of the matrix $WW^\top$ of the student times a coefficient the source fixes as $\frac{\kappa}{4\beta}$, with $\kappa$ the width ratio of the student and $\beta$ the inverse temperature of the noise of its [[Overdamped Langevin diffusion|Langevin dynamics]]. The coefficient is fixed by the prior of the [[Bayes-optimal setting]]: the source sets the penalty to be the negative logarithm of that prior — the teacher's weights being i.i.d. Gaussian, which induces a Wishart prior on the product of the teacher's weights, the prior the student's penalty is matched to — and the temperature is then fixed, for a different purpose, so that the stationary measure of the Langevin dynamics at the inverse temperature $\beta = \alpha/\Delta$ coincides with the Bayes-optimal posterior of the setting; the two are not the same choice.

```quote
In Maillard et al., (2024), the prior on the weights $W$ is chosen to be Gaussian, inducing a Wishart distribution for $WW^{\top}$. In our framework, this corresponds to a $\ell_{2}$-regularization: [...] The regularization term $\Omega$ has already been chosen to match the prior distribution.
```

> [!notation]
> - $\beta$ — the inverse temperature of the noise of the Langevin dynamics on the regularized empirical loss: the strength of the noise, at zero noise the gradient flow; the Bayes-optimal temperature is $\beta = \alpha/\Delta$.
> - $\Delta$ — the variance of the noise that each hidden unit of the teacher adds to its output; the Bayes-optimal temperature is $\beta = \alpha/\Delta$.
> - $\alpha$ — the sample complexity of the quadratic-activation model: the number of training samples per squared input dimension, $n/d^2$.
> - $\kappa$ — the width ratio of the student of the quadratic-activation model: its number of hidden units over the input dimension, $m/d$.

## Remarks

- The condition ties the penalty to the prior and the temperature to the noise: with the coefficient fixed as the source fixes it and the temperature at $\alpha/\Delta$, the stationary measure of the dynamics is the posterior of the [[Bayes-optimal setting]]; the source does not state what the stationary measure is otherwise.
- The source states the coefficient for the Bayes-optimal matching it proves in Appendix F.5; its long-time equations of Section 3.2 use a free positive $\ell_2$ penalty, the trace of $WW^\top$ times a strength $\lambda>0$, and its zero-temperature limit recovers the gradient flow at any fixed $\lambda$ (Appendix F.4.1).
- The prior of the [[Bayes-optimal setting]] of [[maillard2024bayes]] is i.i.d. standard Gaussian over the teacher's weights; the penalty above is the one its negative logarithm gives, up to the normalization the source fixes by the width ratio $\kappa$.