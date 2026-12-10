---
type: result
summary: In a feedforward rectified network the Fisher information matrix is degenerate at every parameter with a nonzero hidden weight or bias, and the Hessian of the divergence is degenerate at a true parameter.
rigor: proved
kind: lemma
provenance: published
source: "[[murfet2023deep]]"
locator: "Appendix A.1, Lemma 2"
assumes: ["[[Rectified linear activation]]", "[[Realizable truth]]", "[[Squared loss]]"]
independent-of: [data, initialization, algorithm, regime]
shows: ["[[Strictly singular model (definition)]]"]
uses: ["[[Strictly singular model (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let the model be a [[Multilayer perceptron]] with $L \ge 2$ layers — at least one hidden layer — whose activation is [[Rectified linear activation|the rectified linear unit]], and let it assign to the label of an input the normal density centred at the network's output with the identity covariance, so that its negative log likelihood is the [[Squared loss]] up to a constant. Let the truth be [[Realizable truth|realizable]] by the network. Then at every parameter at which some weight or bias of a hidden unit is nonzero, the Fisher information matrix of the model is degenerate, and if that parameter is one at which the network reproduces the truth, the Hessian of the divergence from the truth is degenerate as well. The model is therefore [[Strictly singular model (definition)|strictly singular]].

```quote
#### Lemma 2 .

Suppose $\sigma=\operatorname{ReLU},c>1$ and that $w\in W$ has at least one weight or bias at a hidden node nonzero. Then the matrix $I(w)$ is degenerate and if $w\in W_{0}$ then the Hessian of $K$ at $w$ is also degenerate.
```

## Proof

In the source, in Appendix A.1. Lemma 1 of the same appendix writes a nontrivial linear combination of the partial derivatives of the network's output with respect to the weights and the bias that enter one hidden unit — the incoming weights and bias of the unit, and the outgoing weights — and shows that it vanishes identically away from the input points at which that unit's pre-activation is zero. The rows of the Fisher information matrix are integrals of products of those derivatives, so they satisfy the same linear dependence and the matrix is degenerate. At a true parameter the second summand of the Hessian of the divergence vanishes, and the same dependence makes the Hessian degenerate. The source identifies the differential operator of Lemma 1 as the infinitesimal generator of the positive scaling symmetry of a rectified network, and notes that this symmetry is not the only source of the degeneracy.

## Remarks

- The source writes the activation as `\sigma`, which is a standard deviation in this wiki and the activation $\varphi$ here, the number of layers as `c`, which is $L$ here, and the parameter as `w`, which is $\theta$ here. Its $I(w)$ is the Fisher information matrix and its $K(w)$ the divergence from the truth.
- The parameter must have a nonzero weight or bias at a hidden unit. A network whose hidden weights and biases are all zero computes a constant, and at that parameter the statement says nothing.
- What the lemma does not say is how far below $p/2$ the learning coefficient of a rectified network is. The source reports estimates of the coefficient for two-layer rectified networks that are more than an order of magnitude below the value that a minimally singular model with the same number of effective directions would give ([[murfet2023deep]], Section 6), and it notes that for a rectified network the divergence from the truth is in general not analytic, so the theory is applied to it with that caveat ([[murfet2023deep]], Appendix A.1, Example 4).
- The degeneracy is a property of the model as a family of distributions and not of a particular training run: it holds at every parameter of the family that is not trivial, whichever algorithm reached it.
