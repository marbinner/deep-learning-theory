---
type: result
summary: Matrix-normalized sharpness is invariant to layerwise rescaling, and the source describes the row-and-column normalized sharpness as having improved invariance.
rigor: heuristic
provenance: published
source: "[[tsuzuku2019normalized]]"
locator: "Equations 13 and 17, Sections 4.2 and 5.2"
assumes: ["[[Bias-free fully connected ReLU network]]"]
uses: ["[[Normalized sharpness]]"]
independent-of: [data, target, objective, initialization, algorithm, regime]
shows: ["[[Rescaling symmetry]]"]
quantity: ["[[Normalized sharpness]]"]
about: ["[[Flat minima]]"]
review: draft
---

The source states that the [[Normalized sharpness|matrix-normalized sharpness]] of Equation 13 is invariant to the layerwise rescaling of Dinh et al. (2017). In Section 5.1 it gives a row-and-column rescaling of the network weights and says this exposes a scale dependence of matrix-wise capacity control and matrix-norm bounds. In Section 5.2 it replaces the single variance per weight matrix by row and column variances and defines the normalized sharpness of Equation 17, which it describes as providing improved invariance over the matrix-normalized version; the conclusion says the measure is invariant to transformations from which prior flatness definitions suffered.

```quote
Intuitively, we scale the sharpness by the scale of each weight matrix. Matrix-normalized sharpness (13) is invariant to the rescaling of parameters proposed in Dinh et al. (2017). [...]
In this section, we point out a scale dependence of matrix-wise capacity control which is similar to the prior flat minima definitions. To remove the scale dependence, we extend matrix-normalized flat minima and define normalized flat minima. The new definition provides improved invariance while enjoying a reduced effective number of parameters in the constant term for a better generalization guarantee. [...]
To address the newly revealed scale dependence in Sec. 5.1, we modify the choice of the hyperprior discussed in Sec. 4.2. We introduce a parameter $\sigma_{i}$ for the $i$-th row and $\sigma^{\prime}_{j}$ for the $j$-th column and use the product of them as variance. [...]
It is invariant to transformations from which the prior definitions of flatness suffered.
```

## Derivation

The source obtains Equation 13 by minimizing the second-order PAC-Bayesian bound over one variance per weight matrix (Section 4.2), and states that the resulting matrix-normalized sharpness is invariant to the layerwise rescaling of Dinh et al. (2017). It then gives a row-and-column rescaling in Section 5.1 that leaves the network function unchanged while changing matrix norms, and says this exposes a scale dependence of matrix-wise capacity control and matrix-norm bounds. Section 5.2 replaces the single variance per weight matrix with row and column variances, yielding Equation 17; the source describes this definition as providing improved invariance and says in the conclusion that it is invariant to the transformations from which earlier flatness definitions suffered.

## Remarks

- The source does not state an explicit neuron-wise invariance theorem for Equation 17; the claims recorded here are the invariance statements the source makes in Sections 4.2 and 5.2 and the conclusion.
- The source also notes that changing the penalty parameter $\lambda$ rescales the measure by a constant factor and therefore preserves the ordering of networks.
