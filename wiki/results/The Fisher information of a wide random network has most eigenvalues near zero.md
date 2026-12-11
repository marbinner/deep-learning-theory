---
type: result
summary: In a wide random fully connected network, the eigenvalues of the Fisher information matrix have a mean of order one over the width and a largest value of order the width.
rigor: proved
kind: theorem
provenance: published
source: "[[karakida2019universal]]"
locator: "Theorem 1 and Theorem 4"
quantity: "[[Fisher information matrix]]"
assumes: ["[[Gaussian inputs with an isotropic covariance]]", "[[Gaussian initialization of a fully connected network]]", "[[Gaussian likelihood with an inverse temperature]]", "[[Width tending to infinity at a fixed depth]]"]
independent-of: [algorithm, target]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let the network be a fully connected feedforward network with the widths and the independent Gaussian weights and biases of [[Gaussian initialization of a fully connected network]], whose inputs are drawn from [[Gaussian inputs with an isotropic covariance]] with unit variance and whose output distribution is [[Gaussian likelihood with an inverse temperature]] with unit precision. Assume that the activation and its derivative are square-integrable on a Gaussian measure, that the number of outputs is of order one, and that the forward and backward chains of the mean-field analysis may be treated as using independent parameter sets (Assumption 1 of the source). Then, in the limit of [[Width tending to infinity at a fixed depth]], the eigenvalues of the [[Fisher information matrix]] at the random parameters have a mean of order one over the width and a largest value of order the width.

```quote
#### Theorem 1 .

Suppose that Assumption 1 holds. In the limit of $M\gg 1$,
the mean of the FIM’s eigenvalues is given by

$\displaystyle m_{\lambda}$
$\displaystyle=C\frac{\kappa_{1}}{M},\ \ \kappa_{1}:=\sum_{l=1}^{L}\ \frac{\alpha_{l-1}}{\alpha}\tilde{q}^{l}\hat{q}^{l-1},$

(13)

where $\alpha:=\sum_{l=1}^{L-1}\alpha_{l}\alpha_{l-1}$.
The macroscopic variables $\hat{q}^{l}$ and $\tilde{q}^{l}$ can be computed recursively, and notably $m_{\lambda}$ is $O(1/M)$.

[...]

#### Theorem 4 .

Suppose that Assumption 1 holds. In the limit of $M\gg 1$, the maximum eigenvalue of the FIM is

$$\lambda_{max}=\alpha\left(\frac{T-1}{T}\kappa_{2}+\frac{1}{T}\kappa_{1}\right)M.$$

(16)
```

## Proof

In the source, Section 3.1 and Section 3.3, with the proofs in Appendix A.1 and Appendix A.4. The mean is the trace of the Fisher divided by the number of parameters, and the trace is computed from the macroscopic variables of the forward and backward signal propagation; the largest eigenvalue is obtained from the dual matrix of the Fisher. The paper checks both against numerical experiments with tanh, ReLU and linear networks (Figure 1).

## Remarks

- The source writes the width as `M` and the Fisher as `F`; this note writes the width as $m$, the wiki's symbol, and keeps the paper's $F$ for the Fisher.
- The paper also gives the second moment of the eigenvalues as a constant of order one (Theorem 3), so that the variance of the distribution is of order one while its mean vanishes with the width; the largest eigenvalue is of order the width (Theorem 4). The paper concludes that most eigenvalues are close to zero while the edge of the distribution is huge (Section 3).
- The paper concludes that the inversion of the Fisher makes the gradient very unstable, and that the damping term in the damped natural gradient is crucial to its performance in deep networks (Section 5).
- The statement is about the Fisher at a random parameter vector, which the paper identifies with the network at initialization; it is not a statement about a trained network.
