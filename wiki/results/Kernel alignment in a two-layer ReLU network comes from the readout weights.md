---
type: result
summary: In a two-layer ReLU network trained by gradient descent on binary labels, the readout block of the tangent kernel grows fastest in the label direction while the first-layer block grows isotropically.
rigor: heuristic
provenance: published
source: "[[shan2021theory]]"
locator: "Section 6.1, Eq. (16)"
assumes: ["[[Two-layer ReLU network with an unnormalized readout]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Orthogonal unit training inputs]]", "[[Binary labels in plus or minus one]]", "[[Gaussian initialization of both layers of a two-layer network]]", "[[Fixed signs of the pre-activations during training]]", "[[Positive label-output correlation during training]]", "[[The activation derivatives are uncorrelated with the readout-weighted features]]", "[[A large number of training examples]]"]
models: ["[[Two-layer network]]"]
quantity: ["[[Kernel-target alignment]]"]
about: ["[[Kernel alignment during training]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Consider a [[Two-layer ReLU network with an unnormalized readout|two-layer ReLU network with an unnormalized readout]] of width $m$,

$$f(x;\theta) = \sum_{j=1}^{m} V_j\, \varphi(w_j^\top x),$$

trained by [[Gradient descent (definition)|gradient descent]] on the [[Squared loss|squared loss]], with [[Orthogonal unit training inputs|orthogonal unit training inputs]] and [[Binary labels in plus or minus one|labels in plus or minus one]]. Suppose the [[Fixed signs of the pre-activations during training|signs of the pre-activations do not change]], that the [[Positive label-output correlation during training|label-output correlation stays positive]], and that the [[The activation derivatives are uncorrelated with the readout-weighted features|activation derivatives are uncorrelated with the readout-weighted features]].

Write the tangent kernel on the training inputs as the sum of its two blocks,

$$K_t = \mathcal{R}_t + \mathcal{S}_t, \qquad (\mathcal{R}_t)_{ij} = \nabla_V f(x_i)^\top \nabla_V f(x_j), \quad (\mathcal{S}_t)_{ij} = \nabla_W f(x_i)^\top \nabla_W f(x_j),$$

and for a unit vector $z \in \mathbb{R}^n$ write $\alpha_t(z) = z^\top \mathcal{R}_t z$ and $\delta_t(z) = z^\top \mathcal{S}_t z$. Then, early in training, where $y - f_t \approx y$,

$$\frac{\mathrm{d}\alpha_t}{\mathrm{d}t}\left(\frac{y}{\lVert y \rVert}\right) \approx \eta\, y^\top f_t, \qquad \left\langle \frac{\mathrm{d}\alpha_t}{\mathrm{d}t}(z) \right\rangle_z \approx \frac{2}{n}\, \eta\, y^\top f_t,$$

so, for a large number of training examples, the readout block grows about $n/2$ times faster in the direction of the labels than its average over directions. The first-layer block satisfies

$$\frac{\mathrm{d}\delta_t}{\mathrm{d}t}(z) \approx \frac{1}{2}\, \eta\, (y - f_t)^\top f_t$$

for every unit vector $z$, so it grows isotropically and does not prefer the label direction. The kernel therefore develops an anisotropy in the direction of $y$: its [[Kernel-target alignment]] rises, and the rise is driven by the readout block.

> [!notation]
> - $\mathcal{R}_t$ — the readout block of the tangent kernel on the training inputs.
> - $\mathcal{S}_t$ — the first-layer block of the tangent kernel on the training inputs.
> - $\alpha_t(z)$ — the bilinear form of the readout block in the direction $z$, $z^\top \mathcal{R}_t z$.
> - $\delta_t(z)$ — the bilinear form of the first-layer block in the direction $z$, $z^\top \mathcal{S}_t z$.
> - $z$ — a unit vector in $\mathbb{R}^n$, the direction in which the kernel is measured.

```quote
We show in Appendix D that gradient descent generates the following dynamics

$$\frac{d\alpha}{dt}\left(\bm{y}/|\bm{y}|\right)\approx\frac{1}{P}\eta\left[\left(\bm{y}-\bm{f}\right)^{T}\bm{y}\right]\left[\bm{y}^{T}\bm{f}\right]$$

$$\left\langle\frac{d\alpha}{dt}\left(\bm{z}\right)\right\rangle_{\bm{z}}\approx\frac{1}{P}2\eta\left(\bm{y}-\bm{f}\right)^{T}\bm{f}$$

$$\forall\bm{z}:\frac{d\beta}{dt}\left(\bm{z}\right)\approx\frac{1}{2}\eta(\bm{y}-\bm{f})^{T}\bm{f}$$

(16)

While these equations are not closed (they depend on $\bm{f}(t)$), it is clear that the dynamics of $\beta(\bm{z})$, and by extension $\bm{K_{W}}$, are independent of $\bm{z}$ and therefore isotropic. On the other hand, we can consider the anisotropy of $\alpha$ by considering early stages of learning where $\bm{y}-\bm{f}\approx\bm{y}$, yielding $\frac{d\alpha}{dt}\left(\bm{y}/|\bm{y}|\right)\approx\eta\bm{y}^{T}\bm{f}$ and $\left\langle\frac{d\alpha}{dt}\left(\bm{z}\right)\right\rangle_{\bm{z}}\approx\frac{1}{P}2\eta\bm{y}^{T}\bm{f}$. Note that $|\bm{y}|^{2}=P$ since $y_{\mu}\in\{\pm 1\}$. These results indicate that $\bm{K_{V}}$ grows $O(P)$ times faster in the direction of $\bm{y}$ than in the other directions.
```

## Derivation

In the source, Appendix D.2. With the signs of the pre-activations fixed, the hidden features are $\varphi(w_j^\top x_i)$. The gradient of the readout block gives Eq. (16) after the sum over units is reduced with the ansatz of Eq. (59): for two different examples, $\sum_j D_j^k V_j \varphi(w_j^\top x_i)$ is approximately half of $\sum_j V_j \varphi(w_j^\top x_i)$, because the activation derivatives are taken to be uncorrelated with the readout-weighted features. For the first-layer block, the sum over examples is reduced with the orthogonality of the inputs, and the block depends on the features only through the readout weights, whose gradient is $\mathrm{d}V_j/\mathrm{d}t = \eta \sum_i (y_i - f_i)\,\varphi(w_j^\top x_i)$; this is what makes $\delta_t$ independent of the direction $z$.

## Remarks

- The result is a heuristic derivation: the assumptions it makes about the trajectory and about the correlation between units are stated by the source as assumptions that its simulations justify, not as consequences of the setup, and the paper's limitations section says the derivation should be made rigorous.
- The source reports the numerical check: in a two-layer ReLU network with $n = 100$ examples of dimension $d = 1000$ and width $m = 2000$, trained by full-batch gradient descent with learning rate 0.1 on random binary labels, the measured growth of the two blocks matches Eq. (16), and the readout block grows much faster in the label direction than in the others (Figure 6).
- The source writes `P` for the number of examples, `K_V` and `K_W` for the two blocks, and `\bm{z}` for the direction; this note writes $n$, $\mathcal{R}_t$, $\mathcal{S}_t$ and $z$.
- The factor $n/2$ is the source's `O(P)`: the readout block grows faster in the label direction by a factor that grows with the number of examples, while the first-layer block does not distinguish directions.
