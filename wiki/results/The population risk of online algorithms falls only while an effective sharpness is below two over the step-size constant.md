---
type: result
summary: "In high dimension the population risk of online SGD, momentum, Adam and Muon falls while a noise-weighted curvature is below two over the step-size constant. On a planted matrix it tends to this value."
rigor: proved
kind: proposition
provenance: published
source: "[[jagannath2026highdimensional]]"
locator: "Section 3.2, Eq. (3.16); Propositions 3.2 and 3.3"
assumes: ["[[Online batches from the data distribution]]", "[[Learning rate of order one over the input dimension]]", "[[A number of online steps of order one over the learning rate]]"]
uses: ["[[Moving-average online algorithm]]", "[[Population risk]]"]
proof-uses: ["[[SGD, momentum, Adam and Muon follow closed equations in the same inner products with different coefficients]]", "[[Adam keeps the direction of a planted matrix at learning rates where SGD and momentum lose it]]"]
models: ["[[Tensor PCA]]", "[[Two-layer network]]", "[[Gaussian mixture classification]]"]
about: ["[[Effective dynamics of summary statistics]]", "[[Edge of stability]]"]
review: draft
---

Train with $\eta = c_\eta/d$ in one of two settings. In the first, the model has a [[Smooth loss of a fixed number of input projections|smooth loss of a fixed number of projections]] of inputs from an [[Isotropic Gaussian mixture with a fixed number of bounded means|isotropic Gaussian mixture]], and the algorithm is online SGD, momentum, Adam or Muon. In the second, the algorithm is online SGD, momentum or Adam on the squared error of [[A fresh noisy copy of the planted tensor at every step|fresh noisy copies of a planted tensor]]. For Adam the start is [[Weights, teachers and class means spread over the coordinates|spread over the coordinates]].

The population risk $R$ at the current parameters is then a function of the statistics $u$ that close. In the limit $d \to \infty$ it changes in the time $t = \eta \times$ steps at the rate

$$\frac{\mathrm{d}R}{\mathrm{d}t} = -F(u) + c_\eta D(u) = -F(u)\Bigl(1 - \frac{c_\eta}{2}\Lambda(u)\Bigr), \qquad \Lambda(u) = \frac{2D(u)}{F(u)},$$

where the second form needs $F(u) > 0$. So the risk falls while $\Lambda(u) < 2/c_\eta$, and it rises while $\Lambda(u) > 2/c_\eta$.

- For online SGD, $\Lambda$ is the limit of a curvature of the population risk, measured along the gradients $\nabla \ell$ of the loss on single examples and divided by $d$:

$$\frac1d\, \frac{\mathbb{E}\bigl[\nabla \ell^\top\, \nabla^2 R\, \nabla \ell\bigr]}{\lVert \nabla R \rVert^2} \to \Lambda(u) .$$

- For a planted matrix, and for online SGD or Adam with the constant under the square root sent to zero after the dimension has gone to infinity, $\Lambda$ tends to $2/c_\eta$ as $t \to \infty$, for every $c_\eta > 0$. This is so both when the weights keep the planted direction and when they lose it.

```quote
Below the boundary $\Gamma_{\mathrm{alg}}^{\mathrm{eff}}=2/c_{\delta}$, the averaged descent contribution dominates and the risk decreases. At the boundary, the instantaneous risk derivative vanishes, and above it, the risk increases.
[...]
Thus the same asymptotic risk condition can occur whether the limiting estimator retains a nonzero signal alignment or loses alignment.
```

> [!notation]
> - $u$ — the vector of summary statistics that close.
> - $F$ — the rate at which the mean search direction lowers the risk. For online SGD it is the limit of $\lVert \nabla R \rVert^2$.
> - $D$ — the rate, for each unit of $c_\eta$, at which the noise and the memory of the search direction raise the risk through its curvature.
> - $\Lambda$ — the effective sharpness, twice the ratio of $D$ to $F$.

## Proof

Section 3.2 of the source, with the calculations in Section 8.3 and in Lemmas 9.4 and 9.5. The risk is a smooth function of the statistics, so its derivative follows from their equations, and the terms are sorted by their power of $c_\eta$. For the planted matrix the limits are computed at the fixed points of the equations.

## Remarks

- **Why the value two over the constant appears.** At a rest point of the equations the risk no longer changes. If $F > 0$ there, the formula leaves only $\Lambda = 2/c_\eta$. The source explains the long-time limit in this way.
- **How it differs from the [[Edge of stability]] of gradient descent.** The source calls this a version of that phenomenon for online algorithms. The curvature here is the one of the population risk, weighted with the noise of single examples. The largest eigenvalue of this Hessian stays bounded in these models, so its product with the learning rate goes to zero with the dimension, far below two (Section 3.2).
- At the start of training the same formula gives the largest learning rate at which the risk falls at first. The source computes it for logistic regression on Gaussian mixtures (Proposition 3.4, Table 2).
- The source calls $\Lambda$ the effective infinity Laplacian and writes it as `Γ^eff`.
