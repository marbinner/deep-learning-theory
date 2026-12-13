---
type: assumption
summary: The training inputs have identity covariance, so that the input directions are uncorrelated and equally scaled.
axis: data
source: "[[saxe2013exact]]"
locator: "Section 1.1"
models: ["[[Deep linear network]]"]
review: draft
---

The training inputs $x_1, \dots, x_n \in \mathbb{R}^d$ satisfy

$$\frac{1}{n} \sum_{i=1}^{n} x_i x_i^\top = I_d ,$$

that is, the uncentered second moment of the inputs is the identity; the inputs are taken to have mean zero. Equivalently, the matrix $X$ whose rows are the inputs satisfies $X^\top X = n I_d$.

```quote
Our fundamental goal is to understand the dynamics of learning in (2) as a function of the input statistics $\Sigma^{11}$ and input-output statistics ${\Sigma^{31}}$. [...] To begin, though, we further simplify the analysis by focusing on the case of orthogonal input representations where $\Sigma^{11}=I$. This assumption will hold exactly for whitened input data, a widely used preprocessing step.
```

## Remarks

- This holds exactly for whitened data, a standard preprocessing step: the inputs are centred, then multiplied by the inverse square root of their covariance.
- The sources normalise the condition differently. [[saxe2013exact]] sums the outer products of the inputs without dividing by the number of samples and sets that sum to the identity, which is the same condition after a rescaling of the inputs. [[arora2019convergence]] divides the sum by the number of samples.
- With whitened inputs the squared error is, up to a constant that does not depend on the weights, the squared distance from the composite map of the network to the input-output correlation matrix; [[arora2019convergence]] states this for its own normalisation.
