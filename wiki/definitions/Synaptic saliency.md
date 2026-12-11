---
type: definition
kind: quantity
summary: A score for a parameter, the product of the derivative of a scalar function of the network's output with the parameter, a class closely related to the scores of SNIP and GraSP and containing the squared magnitude score.
source: "[[tanaka2020pruning]]"
locator: "Section 4, Eq. (1)"
review: draft
---

Let $f(x;\theta)$ be a feed-forward network with parameters $\theta \in \mathbb{R}^p$ and let $\mathcal{R}$ be a scalar function of its output. The **synaptic saliency** of a parameter $\theta_j$ is the product of the derivative of $\mathcal{R}$ with respect to the parameter and the parameter itself,

$$\zeta_j = \frac{\partial \mathcal{R}}{\partial \theta_j} \, \theta_j , \qquad \zeta(\theta) = \nabla_\theta \mathcal{R} \odot \theta .$$

The class contains several scores used for pruning: with $\mathcal{R}$ the training objective it is the score of Skeletonization up to sign, and its absolute value, normalized over the connections, is the [[Connection sensitivity|score of SNIP]]. The source says that the score of GraSP, $-\theta \odot H \nabla_\theta \mathcal{R}$, with $H$ the Hessian of the objective and $\nabla_\theta \mathcal{R}$ its gradient, is closely related to the class rather than an instance of it, and that the class does not encompass every score used for pruning (Section 4). The squared magnitude of the weights is the synaptic saliency of the function $\mathcal{R}(\theta) = \frac{1}{2} \lVert \theta \rVert^2$, whose derivative is $\theta$; the source notes that this score is algorithmically equivalent to the magnitude score.

> [!notation]
> - $\mathcal{R}$ — a scalar function of the network's output, such as the training objective.
> - $\zeta_j$ — the synaptic saliency of parameter $j$.

```quote
Synaptic saliency is a class of score metrics that can be expressed as the Hadamard product

$$\mathcal{S}(\theta)=\frac{\partial\mathcal{R}}{\partial\theta}\odot\theta,$$

(1)

where $\mathcal{R}$ is a scalar loss function of the output $y$ of a feed-forward network parameterized by $\theta$. When $\mathcal{R}$ is the training loss $\mathcal{L}$, the resulting synaptic saliency metric is equivalent (modulo sign) to $-\frac{\partial\mathcal{L}}{\partial\theta}\odot\theta$, the score metric used in Skeletonization [1], one of the first network pruning algorithms. The resulting metric is also closely related to $\left|\frac{\partial\mathcal{L}}{\partial\theta}\odot\theta\right|$ the score used in SNIP [13], $-\left(H\frac{\partial\mathcal{L}}{\partial\theta}\right)\odot\theta$ the score used in GraSP, and $\left(\frac{\partial\mathcal{L}}{\partial\theta}\odot\theta\right)^{2}$ the score used in the pruning after training algorithm Taylor-FO [28].
```

## Remarks

- The source writes the parameters as `θ`, the scalar as `R`, the score as `S(θ)` and the gradient as `∂R/∂θ`; this page keeps $\theta$ and $\zeta$ and writes the scalar as $\mathcal{R}$, because $R$ is the risk in this wiki's notation.
- A score in this class is what the source calls a gradient-based score, and its conservation law is the subject of [[Neuron-wise conservation of synaptic saliency]].
- The class does not contain every score used for pruning: the source says that it does not encompass all of them, and the score of GraSP enters only through the Hessian-vector product that this page writes as $-\theta \odot H \nabla_\theta \mathcal{R}$ (Section 4).
