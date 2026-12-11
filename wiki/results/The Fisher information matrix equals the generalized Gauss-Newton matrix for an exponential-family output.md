---
type: result
summary: When the loss is the negative log-density of an exponential family whose natural parameter is the network output, the Fisher information matrix equals the generalized Gauss-Newton matrix of the loss.
rigor: proved
kind: proposition
provenance: published
source: "[[martens2020natural]]"
locator: "Section 9.2"
quantity: "[[Fisher information matrix]]"
assumes: ["[[Exponential-family output with the network output as its natural parameter]]"]
independent-of: [data, target, architecture, initialization, algorithm, regime]
review: draft
---

Under [[Exponential-family output with the network output as its natural parameter]], the [[Fisher information matrix]] of the model equals the matrix obtained by dropping the second term of the [[Generalized Gauss-Newton decomposition]]: the average over the training examples of the Jacobian of the network output with respect to the parameters, times the Hessian of the loss with respect to that output, times the Jacobian. The source calls this matrix the generalized Gauss-Newton matrix.

```quote
First, note that $L(y,z)$ might not even be convex in $z$, so that it wouldn’t define a valid GGN matrix. But even if $L(y,z)$ is convex in $z$, it won’t be true in general that $F_{R}=H_{L}$, and so the GGN and Fisher will differ. However, there is an important class of $R_{y|z}$’s for which $F_{R}=H_{L}$ will hold, provided that we have $L(y,z)=-\log r(y|z)$ (putting us in the framework of Section 4).

Notice that $F_{R}=-\operatorname{E}_{R_{y|f(x,\theta)}}[H_{\log r(y|z)}]$, and $H_{L}=-H_{\log r(y|z)}$ (which follows from $L(y,z)=-\log r(y|z)$). Thus, the two matrices being equal is equivalent to the condition

$\displaystyle\operatorname{E}_{R_{y|f(x,\theta)}}[H_{\log r(y|z)}]=H_{\log r(y|z)}$.

(8)

While this condition may seem arbitrary, it is actually very natural and holds in the important case where $R_{y|z}$ corresponds to an exponential family model with “natural” parameters given by $z$.
```

## Proof

In the source, Section 9.2. The Fisher and the generalized Gauss-Newton matrix have the same form, an average over the training examples of the Jacobian of the output times an inner matrix times the Jacobian; the inner matrix of the Fisher is the Fisher of the predictive distribution and that of the generalized Gauss-Newton matrix is the Hessian of the loss. The two are equal exactly when the expected Hessian of the log-density under the predictive distribution equals the Hessian itself, which holds for an exponential family whose natural parameter is the output, because the Hessian of the log-density is then the negative Hessian of the normalizing constant and does not depend on the label.

## Remarks

- The source writes the predictive distribution as `R_{y|z}`, its density as `r(y|z)`, the loss as `L(y,z)`, the network output as `z` and the inner matrices as `F_R` and `H_L`. This note names them in words and links the decomposition.
- The equality is a condition on the loss and on the predictive distribution, not on the architecture: the network output can be any differentiable function of the parameters and the input. The source notes that the generalized Gauss-Newton matrix depends on how the loss and the network are separated, while the Fisher does not (Section 9.2).
- The generalized Gauss-Newton matrix is defined by dropping a term only when the loss is convex in the output; the Fisher is defined without that condition. The source uses the Fisher to extend the matrix to losses that are not convex in the output, such as the negative log-density of a normal with a learned variance (Section 9.2).
- The source cites Park et al. (2000), Heskes (2000) and Pascanu and Bengio (2014) for earlier statements of the equivalence in special cases, and proves the general form here (Section 9.2).
