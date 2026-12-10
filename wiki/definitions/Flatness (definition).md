---
type: definition
kind: property
summary: A minimum of the training objective whose loss rises only slowly under a perturbation of the parameters, the property that the flatness of minima hypotheses attribute to better-generalizing solutions.
source: "[[keskar2016large]]"
locator: "Section 2.1"
review: draft
---

A local minimum $\theta^\star$ of the training objective $\mathcal{L}$ is **flat** if the loss rises only slowly under a perturbation of the parameters, and **sharp** if it rises quickly; this page states the comparison by a bound on that increase. A minimum is flat when, for perturbations $\delta$ of a size that the comparison fixes,

$$\mathcal{L}(\theta^\star + \delta) - \mathcal{L}(\theta^\star) \le \varepsilon ,$$

for a small $\varepsilon$, and sharp when the increase under the same kind of perturbation is larger. The source states the pair by how the loss varies in a neighbourhood rather than by a tolerance: a flat minimizer is one for which the function varies slowly in a relatively large neighbourhood, and a sharp minimizer one for which it increases rapidly in a small neighbourhood ([[keskar2016large]], Section 2.1). Whether a minimum is flat is a statement about the loss around it, and not about the value of the loss at it: two minima with the same training loss differ in flatness.

> [!notation]
> - $\delta$ — a perturbation of the parameters, a vector in parameter space.
> - $\varepsilon$ — the tolerance on the increase of the loss that separates a flat from a sharp minimum.

```quote
The lack of generalization ability is due to the fact that large-batch methods tend to converge to sharp minimizers of the training function. These minimizers are characterized by a significant number of large positive eigenvalues in $\nabla^{2}f(x)$, and tend to generalize less well. In contrast, small-batch methods converge to flat minimizers characterized by having numerous small eigenvalues of $\nabla^{2}f(x)$.
```

## Remarks

- The source defines the property by comparison rather than by a constant: it defines the sharpness of a solution as the largest value the training loss attains in a neighbourhood of it, normalised by one plus the loss at it ([[keskar2016large]], Section 2.2.2). The definition here states the comparison that the source makes of it; the source's own symbol for the perturbation in its robust-optimization form is `Δx`.
- Flatness in this sense is not the same as a small [[Sharpness (definition)|sharpness]]: the sharpness is the largest eigenvalue of the Hessian at the point, while flatness is about the rise of the loss along perturbations, which a small curvature makes slow but which higher-order terms can also make slow. The two notions are related but do not coincide, and the sources that measure one do not always mean the other.
- [[keskar2016large]] report that large-batch solutions are sharper and generalize worse than small-batch ones, and support the view that sharp minima generalize poorly. The hypothesis that flatness is the reason good generalization happens is the subject of [[Flat minima]].
- A minimum can be sharp in this sense and still generalize: [[dinh2017sharp]] show that the sharpness of a minimum depends on the parameterization of the network, and that rescaling the weights of a layer can make a minimum arbitrarily sharp when the parametrization is also allowed to change, without changing the function it computes. The flatness of a minimum is therefore not a property of the function alone.