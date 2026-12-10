---
type: definition
kind: quantity
summary: The feature kernel of a layer is the average inner product of its activations at two times, and the gradient kernel the same for the signals that backpropagation carries into it.
source: "[[bordelon2022self]]"
locator: "Section 2, Eq. (2)"
assumes: ["[[Feature-learning parameterization]]"]
review: draft
---

For a network of $L$ hidden layers in the [[Feature-learning parameterization]], let $h^{(l)}_i(t)$ be the vector of pre-activations of layer $l$ on the training input $x_i$ at time $t$, and let $g^{(l)}_i(t)$ be the vector of signals that backpropagation carries into layer $l$ at time $t$. The **feature kernel** and the **gradient kernel** of layer $l$ are the $n \times n$ matrices with entries

$$\Phi^{(l)}_{ij}(t,t')=\frac{1}{m}\,\varphi\bigl(h^{(l)}_i(t)\bigr)^\top\varphi\bigl(h^{(l)}_j(t')\bigr),\qquad G^{(l)}_{ij}(t,t')=\frac{1}{m}\,g^{(l)}_i(t)^\top g^{(l)}_j(t'),$$

for $i, j \in [n]$ and two times $t$ and $t'$. They are the pair from which the neural tangent kernel at time $t$ is assembled, $\hat\Theta_t(x_i, x_j)=\sum_{l=0}^{L}G^{(l+1)}_{ij}(t,t)\,\Phi^{(l)}_{ij}(t,t)$, with $\Phi^{(0)}_{ij}=x_i^\top x_j/d$ and $G^{(L+1)}_{ij}=1$.

> [!notation]
> - $\Phi^{(l)}$ — the feature kernel of layer $l$: the average inner product of the activations of two inputs at two times.
> - $G^{(l)}$ — the gradient kernel of layer $l$: the average inner product of the signals that backpropagation carries into it at two times.
> - $g^{(l)}_i(t)$ — the vector of signals that backpropagation carries into layer $l$ on the training input $x_i$ at time $t$.

```quote
The relevant dynamical objects to characterize feature learning are feature and gradient kernels for each hidden layer $\ell\in\{1,...,L\}$, defined as

$\displaystyle\Phi^{\ell}_{\mu\alpha}(t,s)=\frac{1}{N}\phi(\bm{h}^{\ell}_{\mu}(t))\cdot\phi(\bm{h}^{\ell}_{\alpha}(s))\ ,\quad G_{\mu\alpha}^{\ell}(t,s)=\frac{1}{N}\bm{g}^{\ell}_{\mu}(t)\cdot\bm{g}^{\ell}_{\alpha}(s).$

(2)
```

## Remarks

- The kernel is a quantity of a training run, not a part of a setup: it is measured at each time, and a statement that determines it names it in `quantity`.
- The source writes the width as `N`, the example index as `\mu`, and the layer index as `\ell`; this note uses $m$, $i$ and $l$.
- At $\gamma_0 = 0$ the feature kernel does not move, and the network is the kernel of its initialization; the gradient kernel is then the kernel of the backpropagated signals at initialization.
