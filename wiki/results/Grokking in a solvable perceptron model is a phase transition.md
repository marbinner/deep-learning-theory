---
type: result
summary: In solvable models where a perceptron trained by gradient flow on linearly separable data reaches zero training error, the test error falls to zero in a phase transition, with a critical exponent that depends on the dimension of the data.
rigor: heuristic
provenance: published
source: "[[zunkovic2022grokking]]"
locator: "Sections 3.1 and 3.2"
assumes: ["[[Linearly separable data]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]"]
about: ["[[Grokking]]", "[[Abrupt transitions in training]]"]
review: draft
---

Let a [[Linearly separable data|linearly separable]] two-class dataset in $\mathbb{R}^D$ be drawn from densities $P^{+}$ and $P^{-}$ with $P^{+}(\tilde{x}) = P^{-}(-\tilde{x})$, and let a perceptron $\hat{y} = w \cdot \tilde{x} + b$ be trained by [[Gradient flow (definition)|gradient flow]] on a squared loss with an $\ell_1$ penalty $\lambda_1$ and an $\ell_2$ penalty $\lambda_2$. The test error is the fraction of samples from the opposite class that the sign of $\hat{y}$ misclassifies, and the grokking time is the time between zero training error and zero test error. The source computes the following exactly, in the limit of infinite training time.

> [!notation]
> - $D$ — the dimension of the input.
> - $P$ — the probability density of the inputs.
> - $N$ — the number of training samples of each class.
> - $g$ — half the minimal distance between the positive and the negative samples.
> - $h$ — the position of the decision boundary, as a function of time.
> - $\delta h$ — the distance of the decision boundary from the boundary of the data.
> - $\nu$ — the critical exponent: the test error near the transition scales as a power of the time to the transition, with this exponent.

- For one-dimensional data from an exponential density with a gap $2g$ between the classes, the test error falls to zero at a finite time in a second-order phase transition, with a critical exponent of $1$ in the time to the transition; the regularisation strengths and the gap change only the prefactor, not the exponent.
- For data uniform in unit balls shifted by $\pm g \in \mathbb{R}^D$ along one axis, the test error near the transition scales as $(t - t_g)^{(D+1)/2}$ for any isotropic density that does not vanish at the ball boundary, so the exponent grows with the dimension; an algebraic divergence of the density at the boundary changes the exponent.
- The grokking probability, the probability that the trained model reaches zero test error, increases with the number of training samples $N$ and with the effective class separation; for an infinitesimal gap and finite $N$ only the $\ell_1$ penalty keeps it finite, and the $\ell_1$ penalty gives a shorter grokking time than the $\ell_2$ penalty at equal strength.

```quote
Obtained critical exponent $\nu=\frac{D+1}{2}$ is universal for isotropic probability densities that do not vanish at the ball boundary and is consistent with the result in Eq. 23. [...] [W]e show that grokking is a phase transition and find exact analytic expressions for the critical exponents, grokking probability, and grokking time distribution.
```

## Derivation

The one-dimensional model has a single parameter $b$, whose flow is linear and solves in closed form; the test error is an explicit function of $b(t)$, and its expansion around the time $t_g$ at which it reaches zero gives the exponent. The $D$-dimensional model is solved the same way, with the weight vector split into the component along the shift and the rest; in the limit of many training samples the matrix that relates them becomes approximately proportional to the identity, and the test error is an integral over the ball boundary whose behaviour as the decision boundary approaches it, that is, as $\delta h$ falls to zero, gives the exponent. The relation between the exponent, the divergence exponent of the density at the boundary and the effective dimension is derived in Section 3.2.4 and checked numerically on the tensor-network model of Section 4.3.

## Remarks

Only the critical exponent does not depend on the initialization. The source says that the grokking probability and the distribution of the grokking time depend on the initial parameters and the evolution of the model, while the exponent depends only on the distribution of the data at the boundary of its domain.

The result is about a perceptron with an explicit penalty, trained by gradient flow; it is a solvable model of grokking, not a measurement on a trained network. The source states that the standard teacher–student rule-learning theory does not describe grokking, and that grokking in its setup is a consequence of the locality of the learned rule. The grokking time measured relative to zero training error is computed in the large-$N$ limit, where the prediction for the distribution is only qualitative.
